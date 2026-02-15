#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryDirective {
    Retry,
    Reauthenticate,
    ClearSession,
    Abort,
}

impl RetryDirective {
    pub fn is_recoverable(self) -> bool {
        matches!(
            self,
            RetryDirective::Retry | RetryDirective::Reauthenticate | RetryDirective::ClearSession
        )
    }
}

pub trait BackoffStrategy {
    fn delay_for_attempt(&self, attempt: usize) -> u64;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeterministicBackoff {
    schedule: Vec<u64>,
    fallback: u64,
}

impl DeterministicBackoff {
    pub fn new(schedule: Vec<u64>, fallback: u64) -> Self {
        Self { schedule, fallback }
    }
}

impl BackoffStrategy for DeterministicBackoff {
    fn delay_for_attempt(&self, attempt: usize) -> u64 {
        let schedule_index = attempt.saturating_sub(1);
        self.schedule
            .get(schedule_index)
            .copied()
            .unwrap_or(self.fallback)
    }
}

pub fn run_with_retry<T, O>(
    mut operation: O,
    backoff: &impl BackoffStrategy,
    max_attempts: usize,
    mut on_retry_wait: impl FnMut(u64),
) -> Result<T, RetryDirective>
where
    O: FnMut() -> Result<T, RetryDirective>,
{
    let total_attempts = max_attempts.max(1);
    let mut attempt = 1_usize;

    loop {
        match operation() {
            Ok(value) => return Ok(value),
            Err(directive) => {
                if !directive.is_recoverable() || attempt >= total_attempts {
                    return Err(directive);
                }

                let delay = backoff.delay_for_attempt(attempt);
                on_retry_wait(delay);
                attempt += 1;
            }
        }
    }
}
