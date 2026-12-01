use std::io;

use crate::{Color, Error, OFF};

const BYTES_PER_LED: usize = 9;
const RESET_BYTES: usize = 96; // 320 µs at 2.4 MHz.

pub(crate) trait Output: Send + 'static {
    fn write_frame(&mut self, bytes: &[u8]) -> io::Result<()>;
}

#[cfg(target_os = "linux")]
pub(crate) fn open(led_count: usize) -> Result<impl Output, Error> {
    use spidev::{SpiModeFlags, Spidev, SpidevOptions};

    let buffer_size = std::fs::read_to_string("/sys/module/spidev/parameters/bufsiz")
        .ok()
        .and_then(|size| size.trim().parse::<usize>().ok())
        .unwrap_or(4096);
    if frame_size(led_count)? > buffer_size {
        return Err(Error::InvalidLedCount);
    }

    let mut device = Spidev::open("/dev/spidev0.0").map_err(Error::Io)?;
    device
        .configure(
            &SpidevOptions::new()
                .bits_per_word(8)
                .max_speed_hz(2_400_000)
                .mode(SpiModeFlags::SPI_MODE_0)
                .build(),
        )
        .map_err(Error::Io)?;
    Ok(device)
}

#[cfg(target_os = "linux")]
impl Output for spidev::Spidev {
    fn write_frame(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.transfer(&mut spidev::SpidevTransfer::write(bytes))
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn open(_: usize) -> Result<impl Output, Error> {
    struct Unsupported;
    impl Output for Unsupported {
        fn write_frame(&mut self, _: &[u8]) -> io::Result<()> {
            Err(io::ErrorKind::Unsupported.into())
        }
    }
    Err::<Unsupported, _>(Error::Io(io::Error::new(
        io::ErrorKind::Unsupported,
        "SPI requires Linux",
    )))
}

fn frame_size(led_count: usize) -> Result<usize, Error> {
    if led_count == 0 {
        return Err(Error::InvalidLedCount);
    }
    led_count
        .checked_mul(BYTES_PER_LED)
        .and_then(|data| data.checked_add(2 * RESET_BYTES))
        .ok_or(Error::InvalidLedCount)
}

pub(crate) struct Strip<T> {
    output: T,
    colors: Vec<Color>,
    frame: Vec<u8>,
}

impl<T: Output> Strip<T> {
    pub(crate) fn new(led_count: usize, output: T) -> Result<Self, Error> {
        let size = frame_size(led_count)?;
        let mut strip = Self {
            output,
            colors: vec![OFF; led_count],
            frame: vec![0; size],
        };
        strip.set_all(OFF)?;
        Ok(strip)
    }

    pub(crate) fn set_one(&mut self, index: usize, color: Color) -> Result<(), Error> {
        let (encoded, _) = self.frame[RESET_BYTES..].as_chunks_mut::<BYTES_PER_LED>();
        for (position, (bytes, &previous)) in encoded.iter_mut().zip(&self.colors).enumerate() {
            encode(if position == index { color } else { previous }, bytes);
        }
        self.output.write_frame(&self.frame).map_err(Error::Io)?;
        self.colors[index] = color;
        Ok(())
    }

    pub(crate) fn set_all(&mut self, color: Color) -> Result<(), Error> {
        let (encoded, _) = self.frame[RESET_BYTES..].as_chunks_mut::<BYTES_PER_LED>();
        for bytes in &mut encoded[..self.colors.len()] {
            encode(color, bytes);
        }
        self.output.write_frame(&self.frame).map_err(Error::Io)?;
        self.colors.fill(color);
        Ok(())
    }
}

fn encode([red, green, blue]: Color, output: &mut [u8; BYTES_PER_LED]) {
    for (channel, bytes) in [green, red, blue]
        .into_iter()
        .zip(output.as_chunks_mut::<3>().0)
    {
        let mut symbols = 0_u32;
        for bit in (0..8).rev() {
            let symbol = if channel & (1 << bit) == 0 {
                0b100
            } else {
                0b110
            };
            symbols = (symbols << 3) | symbol;
        }
        bytes.copy_from_slice(&symbols.to_be_bytes()[1..]);
    }
}
