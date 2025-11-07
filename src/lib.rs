

// #![no_std]
#![cfg_attr(all(not(test), feature = "firmware"), no_std)]


pub const BUFFER_LEN: usize = 3;


pub struct DurationBuffer {
    samples: [u64; BUFFER_LEN],
}

impl DurationBuffer {

    pub const fn new() -> Self {
        Self { samples: [0; BUFFER_LEN] }
    }


    pub fn insert(&mut self, index: usize, sample_us: u64) {
        self.samples[index % BUFFER_LEN] = sample_us;
    }


    pub fn average(&self) -> u64 {
        let mut sum: u64 = 0;
        for s in &self.samples {
            sum += s;
        }
        sum / BUFFER_LEN as u64
    }

    pub fn samples(&self) -> &[u64; BUFFER_LEN] {
        &self.samples
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_average_full_buffer() {
        let mut buf = DurationBuffer::new();
        buf.insert(0, 100);
        buf.insert(1, 200);
        buf.insert(2, 300);
        assert_eq!(buf.samples(), &[100, 200, 300]);
        assert_eq!(buf.average(), 200);
    }

    #[test]
    fn insert_wraps_and_overwrites_oldest() {
        let mut buf = DurationBuffer::new();
        buf.insert(0, 10);
        buf.insert(1, 20);
        buf.insert(2, 30);
        buf.insert(3, 40);
        assert_eq!(buf.samples(), &[40, 20, 30]);
        assert_eq!(buf.average(), (40 + 20 + 30) / BUFFER_LEN as u64);
    }

    #[test]
    fn insert_with_large_index_wraps_correctly() {
        let mut buf = DurationBuffer::new();
        buf.insert(5, 55); // 5 % 3 = 2
        buf.insert(8, 88); // 8 % 3 = 2
        buf.insert(4, 44); // 4 % 3 = 1
        assert_eq!(buf.samples(), &[0, 44, 88]);
    }
}


