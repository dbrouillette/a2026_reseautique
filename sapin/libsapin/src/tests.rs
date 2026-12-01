use super::*;

struct RecordingOutput(Sender<Vec<u8>>);

impl spi::Output for RecordingOutput {
    fn write_frame(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.0.send(bytes.to_vec()).map_err(io::Error::other)
    }
}

fn recording_strip() -> (LightStrip, Receiver<Vec<u8>>) {
    let (sender, frames) = mpsc::channel();
    let strip = LightStrip::start(2, RecordingOutput(sender)).unwrap();
    (strip, frames)
}

fn frame(frames: &Receiver<Vec<u8>>) -> Vec<u8> {
    frames.recv_timeout(Duration::from_secs(2)).unwrap()
}

fn step(index: usize, color: Option<Color>, delay_ms: u32) -> Step {
    Step {
        index,
        color,
        delay_ms,
    }
}

#[test]
fn writes_complete_grb_frames_for_individual_and_all_commands() {
    let (strip, frames) = recording_strip();
    let initial = frame(&frames);
    let zero = [0x92, 0x49, 0x24]; // Eight 100 symbols.
    let full = [0xdb, 0x6d, 0xb6]; // Eight 110 symbols.
    assert_eq!(initial.len(), 210);
    assert!(initial[..96]
        .iter()
        .chain(&initial[114..])
        .all(|&byte| byte == 0));
    assert_eq!(initial[96..114], zero.repeat(6));

    strip.turn_on(1, [255, 0, 0]).unwrap();
    assert_eq!(
        frame(&frames)[96..114],
        [zero, zero, zero, zero, full, zero].concat()
    );
    strip.turn_off(1).unwrap();
    assert_eq!(frame(&frames), initial);
    strip.turn_all_on([0, 255, 255]).unwrap();
    assert_eq!(
        frame(&frames)[96..114],
        [full, zero, full].repeat(2).concat()
    );
    strip.turn_all_off().unwrap();
    assert_eq!(frame(&frames), initial);
}

#[test]
fn plays_and_waits_through_the_final_step() {
    let (strip, frames) = recording_strip();
    let initial = frame(&frames);
    let start = std::time::Instant::now();
    strip
        .play_sequence(vec![step(0, Some([32, 0, 0]), 30), step(0, None, 30)])
        .unwrap();
    assert!(start.elapsed() >= Duration::from_millis(60));
    assert_ne!(frame(&frames), initial);
    assert_eq!(frame(&frames), initial);
}

#[test]
fn invalid_command_keeps_playback_running_and_valid_command_interrupts() {
    let (strip, frames) = recording_strip();
    let initial = frame(&frames);
    thread::scope(|scope| {
        let playing = scope.spawn(|| strip.play_sequence(vec![step(0, Some([32, 0, 0]), 10_000)]));
        let lit = frame(&frames);
        assert!(matches!(
            strip.play_sequence(vec![step(0, None, 0), step(2, None, 0)]),
            Err(Error::InvalidIndex(2))
        ));
        assert!(!playing.is_finished());
        strip.turn_on(1, [0, 32, 0]).unwrap();
        assert!(matches!(
            playing.join().unwrap(),
            Err(Error::SequenceInterrupted)
        ));
        let updated = frame(&frames);
        assert_eq!(lit[96..105], updated[96..105]);
        assert_ne!(initial[105..114], updated[105..114]);
    });
}

#[cfg(feature = "tcp-server")]
#[test]
fn authenticates_each_frame_and_accepts_fragmented_and_coalesced_frames() {
    use std::{
        io::{Read, Write},
        net::TcpStream,
    };

    fn request(opcode: u8, payload: &[u8]) -> Vec<u8> {
        [
            tcp::PASSWORD.as_slice(),
            &[opcode],
            &(payload.len() as u32).to_be_bytes(),
            payload,
        ]
        .concat()
    }

    let (mut strip, frames) = recording_strip();
    let initial = frame(&frames);
    let listener = tcp::Server::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    strip.attach_server(listener).unwrap();
    let connect = || {
        let stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream
    };
    let mut first = connect();
    let mut second = connect();
    let mut status = [255];

    let mut sequence = vec![0, 0, 0, 1, 1, 32, 0, 0];
    sequence.extend_from_slice(&10_000_u32.to_be_bytes());
    let packet = request(5, &sequence);
    first.write_all(&packet[..3]).unwrap();
    first.write_all(&packet[3..12]).unwrap();
    first.write_all(&packet[12..]).unwrap();
    assert_ne!(frame(&frames), initial);

    second
        .write_all(&[request(1, &[0; 6]), request(4, &[])].concat())
        .unwrap();
    let mut statuses = [255; 2];
    second.read_exact(&mut statuses).unwrap();
    assert_eq!(statuses, [1, 0]);
    first.read_exact(&mut status).unwrap();
    assert_eq!(status, [2]);
    assert_eq!(frame(&frames), initial);

    let mut wrong = *tcp::PASSWORD;
    wrong[7] ^= 1;
    second.write_all(&wrong).unwrap();
    assert_eq!(second.read(&mut status).unwrap(), 0);
    assert!(matches!(frames.try_recv(), Err(mpsc::TryRecvError::Empty)));

    let mut oversized = connect();
    let header = [tcp::PASSWORD.as_slice(), &[4], &65_537_u32.to_be_bytes()].concat();
    oversized.write_all(&header).unwrap();
    oversized.read_exact(&mut status).unwrap();
    assert_eq!(status, [1]);
    assert_eq!(oversized.read(&mut status).unwrap(), 0);

    // Shutdown also cancels a remote sequence and releases the listener.
    first.write_all(&packet).unwrap();
    assert_ne!(frame(&frames), initial);
    drop(strip);
    assert!(tcp::Server::bind(address).is_ok());
}
