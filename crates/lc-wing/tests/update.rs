use super::*;

/// A flash in RAM.
struct Ram {
    image: [u8; 20_000],
    prepared: bool,
    installed: bool,
}

impl Sink for Ram {
    fn prepare(&mut self, _size: u32) -> Result<(), FlashError> {
        self.image = [0xFF; 20_000];
        self.prepared = true;
        Ok(())
    }
    fn write(&mut self, offset: u32, data: &[u8]) -> Result<(), FlashError> {
        let at = offset as usize;
        self.image[at..at + data.len()].copy_from_slice(data);
        Ok(())
    }
    fn install(&mut self) -> Result<(), FlashError> {
        self.installed = true;
        Ok(())
    }
}

fn image() -> [u8; 10_000] {
    core::array::from_fn(|at| (at * 7 % 251) as u8)
}

fn send(receiver: &mut Receiver, ram: &mut Ram, image: &[u8], crc: u32) -> Reply {
    let size = image.len() as u32;
    let begin = Step::Begin {
        target: Target::Programmer,
        size,
        crc,
    };
    assert_eq!(receiver.step(ram, &begin), Reply::Ready { next: 0 });
    for (index, part) in image.chunks(CHUNK).enumerate() {
        let mut data = [0; CHUNK];
        data[..part.len()].copy_from_slice(part);
        let step = Step::Chunk {
            offset: (index * CHUNK) as u32,
            len: part.len() as u8,
            data,
        };
        let reply = receiver.step(ram, &step);
        // A lost answer: the same chunk again changes nothing.
        if index == 3 {
            assert_eq!(receiver.step(ram, &step), reply);
        }
    }
    receiver.step(ram, &Step::End)
}

#[test]
fn a_whole_image_is_written_and_installed() {
    let mut ram = Ram {
        image: [0; 20_000],
        prepared: false,
        installed: false,
    };
    let mut receiver = Receiver::new();
    let image = image();
    assert_eq!(
        send(&mut receiver, &mut ram, &image, crc32(0, &image)),
        Reply::Done
    );
    assert!(ram.installed);
    assert_eq!(&ram.image[..image.len()], &image[..]);
}

#[test]
fn a_damaged_image_is_never_installed() {
    let mut ram = Ram {
        image: [0; 20_000],
        prepared: false,
        installed: false,
    };
    let mut receiver = Receiver::new();
    let image = image();
    let reply = send(&mut receiver, &mut ram, &image, crc32(0, &image) ^ 1);
    assert_eq!(reply, Reply::Failed(Fail::Crc));
    assert!(!ram.installed, "the running firmware stays");
    let gap = Step::Chunk {
        offset: 100,
        len: 1,
        data: [0; CHUNK],
    };
    assert_eq!(receiver.step(&mut ram, &gap), Reply::Failed(Fail::Order));
}

#[test]
fn the_crc_is_the_usual_one() {
    assert_eq!(crc32(0, b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(crc32(0, b"1234"), b"56789"), 0xCBF4_3926);
}

#[test]
fn seven_bit_packing_round_trips() {
    let bytes: [u8; 34] = core::array::from_fn(|at| (at as u8).wrapping_mul(37) | 0x80);
    let mut packed = [0u8; 40];
    let n = pack7(&bytes, &mut packed);
    assert_eq!(n, 39);
    assert!(packed[..n].iter().all(|byte| *byte < 0x80));
    let mut back = [0u8; 34];
    assert_eq!(unpack7(&packed[..n], &mut back), 34);
    assert_eq!(back, bytes);
}
