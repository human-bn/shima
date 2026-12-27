use std::time::Instant;

const LENGTH: f64 = 30.0;

pub struct Job {
    begin: Instant,
}

impl Job {
    pub fn start() -> Self {
        Self {
            begin: Instant::now(),
        }
    }

    pub fn seconds(&self) -> f64 {
        self.begin.elapsed().as_secs_f64().min(LENGTH)
    }
}
