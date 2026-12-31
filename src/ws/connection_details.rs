use std::time::Instant;

#[derive(Debug)]
pub struct ConnectionDetails {
    count: usize,
    wait: Wait,
    connection_instant: Option<Instant>,
}

#[derive(Debug)]
enum Wait {
    Short,
    Long,
}

impl Wait {
    const fn as_ms(&self) -> u64 {
        match self {
            Self::Short => 5_000,
            Self::Long => 60_000,
        }
    }
}

impl ConnectionDetails {
    pub const fn new() -> Self {
        Self {
            count: 0,
            wait: Wait::Short,
            connection_instant: None,
        }
    }

    /// increase attempt count, and set delay to long if 20+ attempts
    /// Set is_connected to 0 and time to none
    pub const fn fail_connect(&mut self) {
        self.count += 1;
        if self.count >= 20 {
            self.wait = Wait::Long;
        }
    }

    /// Delay before the next attempt, depending on how many attempts already failed
    pub const fn delay_ms(&self) -> u64 {
        if self.count > 0 { self.wait.as_ms() } else { 0 }
    }

    /// called on each connect, to reset connection, count etc
    pub fn valid_connect(&mut self) {
        self.wait = Wait::Short;
        self.count = 0;
        self.connection_instant = Some(Instant::now());
        tracing::debug!(
            "{}",
            jiff::ZonedDateTime::now()
                .timestamp()
                .strftime("%Y-%m-%d %H:%M:%S")
        );
    }
}
