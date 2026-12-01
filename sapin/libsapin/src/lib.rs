//! Control a WS2812B strip on Raspberry Pi through SPI0 MOSI.

mod spi;

#[cfg(feature = "python")]
mod python;
#[cfg(feature = "tcp-server")]
mod tcp;

use std::{
    fmt, io,
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::Duration,
};

/// Red, green, and blue intensity, in that order.
pub type Color = [u8; 3];

/// Change a single zero-based light, then wait for the given number of milliseconds.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub index: usize,
    /// A color turns the light on. Use `None` to turn it off.
    pub color: Option<Color>,
    pub delay_ms: u32,
}

#[derive(Debug)]
pub enum Error {
    InvalidLedCount,
    InvalidIndex(usize),
    EmptySequence,
    SequenceInterrupted,
    Io(io::Error),
    #[cfg(feature = "tcp-server")]
    Server(io::Error),
    WorkerStopped,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLedCount => write!(formatter, "the LED count must fit one SPI frame"),
            Self::InvalidIndex(index) => write!(formatter, "LED index {index} is out of range"),
            Self::EmptySequence => write!(formatter, "a sequence needs at least one step"),
            Self::SequenceInterrupted => {
                write!(formatter, "sequence interrupted by another command")
            }
            Self::Io(error) => write!(formatter, "SPI or worker I/O error: {error}"),
            #[cfg(feature = "tcp-server")]
            Self::Server(error) => write!(formatter, "TCP server error: {error}"),
            Self::WorkerStopped => write!(formatter, "the light worker stopped"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            #[cfg(feature = "tcp-server")]
            Self::Server(error) => Some(error),
            _ => None,
        }
    }
}

const OFF: Color = [0; 3];

/// Owns the strip and, with `tcp-server`, its TCP listener.
pub struct LightStrip {
    controller: Controller,
    worker: Option<JoinHandle<()>>,
    #[cfg(feature = "tcp-server")]
    server: Option<tcp::Server>,
}

impl LightStrip {
    /// Open SPI0, initialize the strip to black, and start the server if compiled in.
    pub fn new(led_count: usize) -> Result<Self, Error> {
        #[cfg(feature = "tcp-server")]
        let listener = tcp::Server::bind("0.0.0.0:4242").map_err(Error::Server)?;
        let strip = Self::start(led_count, spi::open(led_count)?)?;
        #[cfg(feature = "tcp-server")]
        let strip = {
            let mut strip = strip;
            strip.attach_server(listener)?;
            strip
        };
        Ok(strip)
    }

    fn start(led_count: usize, output: impl spi::Output) -> Result<Self, Error> {
        let mut strip = spi::Strip::new(led_count, output)?;
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("sapin-lights".into())
            .spawn(move || run_worker(&mut strip, receiver))
            .map_err(Error::Io)?;
        Ok(Self {
            controller: Controller { led_count, sender },
            worker: Some(worker),
            #[cfg(feature = "tcp-server")]
            server: None,
        })
    }

    #[cfg(feature = "tcp-server")]
    fn attach_server(&mut self, listener: std::net::TcpListener) -> Result<(), Error> {
        self.server =
            Some(tcp::Server::start(listener, self.controller.clone()).map_err(Error::Server)?);
        Ok(())
    }

    pub fn turn_on(&self, index: usize, color: Color) -> Result<(), Error> {
        self.controller.submit(Command::One(index, color))
    }

    pub fn turn_off(&self, index: usize) -> Result<(), Error> {
        self.turn_on(index, OFF)
    }

    pub fn turn_all_on(&self, color: Color) -> Result<(), Error> {
        self.controller.submit(Command::All(color))
    }

    pub fn turn_all_off(&self) -> Result<(), Error> {
        self.turn_all_on(OFF)
    }

    /// Play once, waiting through the final delay. Another valid command can interrupt playback.
    pub fn play_sequence(&self, steps: Vec<Step>) -> Result<(), Error> {
        self.controller.submit(Command::Sequence(steps))
    }
}

impl Drop for LightStrip {
    fn drop(&mut self) {
        #[cfg(feature = "tcp-server")]
        if let Some(server) = &self.server {
            server.stop();
        }
        let _ = self.controller.sender.send(Message::Stop);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

enum Command {
    One(usize, Color),
    All(Color),
    Sequence(Vec<Step>),
}

enum Message {
    Apply(Command, Sender<Result<(), Error>>),
    Stop,
}

#[derive(Clone)]
struct Controller {
    led_count: usize,
    sender: Sender<Message>,
}

impl Controller {
    fn submit(&self, command: Command) -> Result<(), Error> {
        let check_index = |index| {
            if index < self.led_count {
                Ok(())
            } else {
                Err(Error::InvalidIndex(index))
            }
        };
        match &command {
            Command::One(index, _) => check_index(*index)?,
            Command::Sequence(steps) => {
                if steps.is_empty() {
                    return Err(Error::EmptySequence);
                }
                for step in steps {
                    check_index(step.index)?;
                }
            }
            Command::All(_) => {}
        };

        let (reply, result) = mpsc::channel();
        self.sender
            .send(Message::Apply(command, reply))
            .map_err(|_| Error::WorkerStopped)?;
        result.recv().unwrap_or(Err(Error::WorkerStopped))
    }
}

fn run_worker(strip: &mut spi::Strip<impl spi::Output>, receiver: Receiver<Message>) {
    let mut next = receiver.recv().ok();
    while let Some(Message::Apply(command, reply)) = next {
        let result = match command {
            Command::One(index, color) => strip.set_one(index, color),
            Command::All(color) => strip.set_all(color),
            Command::Sequence(steps) => {
                let (result, pending) = play(strip, &receiver, steps);
                if let Some(message) = pending {
                    next = Some(message);
                    let _ = reply.send(result);
                    continue;
                }
                result
            }
        };
        let _ = reply.send(result);
        next = receiver.recv().ok();
    }
}

fn play(
    strip: &mut spi::Strip<impl spi::Output>,
    receiver: &Receiver<Message>,
    steps: Vec<Step>,
) -> (Result<(), Error>, Option<Message>) {
    for step in steps {
        if let Err(error) = strip.set_one(step.index, step.color.unwrap_or(OFF)) {
            return (Err(error), None);
        }
        match receiver.recv_timeout(Duration::from_millis(step.delay_ms.into())) {
            Ok(next) => return (Err(Error::SequenceInterrupted), Some(next)),
            Err(RecvTimeoutError::Disconnected) => return (Err(Error::WorkerStopped), None),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    (Ok(()), None)
}

#[cfg(test)]
mod tests;
