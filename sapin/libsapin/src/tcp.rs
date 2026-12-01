use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream, ToSocketAddrs},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use crate::{Command, Controller, Error, Step, OFF};

pub(crate) const PASSWORD: &[u8; 8] = b"\x00ABCDEFG";
const MAX_PAYLOAD: usize = 64 * 1024;
const MAX_CLIENTS: usize = 32;
const POLL_INTERVAL: Duration = Duration::from_millis(50);
const FRAME_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) struct Server {
    stopping: Arc<AtomicBool>,
    listener: Option<JoinHandle<()>>,
}

impl Server {
    pub(crate) fn bind(address: impl ToSocketAddrs) -> io::Result<TcpListener> {
        let listener = TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        Ok(listener)
    }

    pub(crate) fn start(listener: TcpListener, controller: Controller) -> io::Result<Self> {
        let stopping = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&stopping);
        let listener = thread::Builder::new()
            .name("sapin-tcp".into())
            .spawn(move || serve(listener, controller, stop))?;
        Ok(Self {
            stopping,
            listener: Some(listener),
        })
    }

    pub(crate) fn stop(&self) {
        self.stopping.store(true, Ordering::Relaxed);
        if let Some(listener) = &self.listener {
            listener.thread().unpark();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
        if let Some(listener) = self.listener.take() {
            let _ = listener.join();
        }
    }
}

fn serve(listener: TcpListener, controller: Controller, stopping: Arc<AtomicBool>) {
    let mut clients: Vec<JoinHandle<()>> = Vec::new();
    while !stopping.load(Ordering::Relaxed) {
        clients.retain(|client| !client.is_finished());
        match listener.accept() {
            Ok((stream, _)) if clients.len() < MAX_CLIENTS => {
                let controller = controller.clone();
                let stopping = Arc::clone(&stopping);
                if let Ok(client) =
                    thread::Builder::new()
                        .name("sapin-client".into())
                        .spawn(move || {
                            let _ = handle_client(stream, &controller, &stopping);
                        })
                {
                    clients.push(client);
                }
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::park_timeout(POLL_INTERVAL)
            }
            Err(_) => break,
        }
    }
    stopping.store(true, Ordering::Relaxed);
    drop(listener);
    for client in clients {
        let _ = client.join();
    }
}

fn handle_client(
    mut stream: TcpStream,
    controller: &Controller,
    stop: &AtomicBool,
) -> io::Result<()> {
    stream.set_read_timeout(Some(POLL_INTERVAL))?;
    stream.set_write_timeout(Some(POLL_INTERVAL))?;
    loop {
        let deadline = Instant::now() + FRAME_TIMEOUT;
        let mut password = [0; 8];
        read_frame_part(&mut stream, &mut password, deadline, stop)?;
        let difference = password
            .iter()
            .zip(PASSWORD)
            .fold(0, |difference, (given, expected)| {
                difference | (given ^ expected)
            });
        if difference != 0 {
            return Ok(());
        }

        let mut header = [0; 5];
        read_frame_part(&mut stream, &mut header, deadline, stop)?;
        let length = u32::from_be_bytes(header[1..].try_into().unwrap()) as usize;
        if length > MAX_PAYLOAD {
            stream.write_all(&[1])?;
            return Ok(());
        }
        let mut payload = vec![0; length];
        read_frame_part(&mut stream, &mut payload, deadline, stop)?;

        let status = match decode(header[0], &payload).map(|command| controller.submit(command)) {
            Some(Ok(())) => 0,
            None | Some(Err(Error::InvalidIndex(_) | Error::EmptySequence)) => 1,
            Some(Err(Error::SequenceInterrupted)) => 2,
            Some(Err(_)) => 3,
        };
        stream.write_all(&[status])?;
    }
}

fn read_frame_part(
    stream: &mut TcpStream,
    mut bytes: &mut [u8],
    deadline: Instant,
    stop: &AtomicBool,
) -> io::Result<()> {
    while !bytes.is_empty() {
        if stop.load(Ordering::Relaxed) || Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        match stream.read(bytes) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(count) => bytes = &mut bytes[count..],
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn decode(opcode: u8, data: &[u8]) -> Option<Command> {
    match (opcode, data) {
        (1, [a, b, c, d, red, green, blue]) => Some(Command::One(
            index([*a, *b, *c, *d])?,
            [*red, *green, *blue],
        )),
        (2, [a, b, c, d]) => Some(Command::One(index([*a, *b, *c, *d])?, OFF)),
        (3, [red, green, blue]) => Some(Command::All([*red, *green, *blue])),
        (4, []) => Some(Command::All(OFF)),
        (5, data) => {
            let (steps, remainder) = data.as_chunks::<12>();
            if steps.is_empty() || !remainder.is_empty() {
                return None;
            }
            let mut sequence = Vec::with_capacity(steps.len());
            for step in steps {
                let color = match step[4] {
                    0 => None,
                    1 => Some(step[5..8].try_into().unwrap()),
                    _ => return None,
                };
                sequence.push(Step {
                    index: index(step[..4].try_into().unwrap())?,
                    color,
                    delay_ms: u32::from_be_bytes(step[8..].try_into().unwrap()),
                });
            }
            Some(Command::Sequence(sequence))
        }
        _ => None,
    }
}

fn index(bytes: [u8; 4]) -> Option<usize> {
    u32::from_be_bytes(bytes).try_into().ok()
}
