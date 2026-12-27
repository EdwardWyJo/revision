//! Small deterministic random generator. A question is fully described by its
//! skill id and seed, so any question can be recreated exactly later on.

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Whole number between `a` and `b`, both included.
    pub fn int(&mut self, a: i64, b: i64) -> i64 {
        debug_assert!(b >= a);
        a + (self.next() % (b - a + 1) as u64) as i64
    }

    /// As `int`, but never zero.
    pub fn nz(&mut self, a: i64, b: i64) -> i64 {
        loop {
            let v = self.int(a, b);
            if v != 0 {
                return v;
            }
        }
    }

    /// Value between `a` and `b` in whole steps of `step`.
    pub fn step(&mut self, a: f64, b: f64, step: f64) -> f64 {
        let n = ((b - a) / step).round() as i64;
        let v = a + self.int(0, n) as f64 * step;
        (v * 1e9).round() / 1e9
    }

    pub fn coin(&mut self) -> bool {
        self.next() & 1 == 0
    }

    pub fn pick<T: Clone>(&mut self, xs: &[T]) -> T {
        xs[(self.next() % xs.len() as u64) as usize].clone()
    }

    pub fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            xs.swap(i, (self.next() % (i as u64 + 1)) as usize);
        }
    }

    /// `n` different whole numbers between `a` and `b`.
    pub fn distinct(&mut self, n: usize, a: i64, b: i64) -> Vec<i64> {
        let mut all: Vec<i64> = (a..=b).collect();
        self.shuffle(&mut all);
        all.truncate(n);
        all
    }
}
