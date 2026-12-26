//! The on/off shortcut: tap Command, tap Command again, then tap Option.

/// Longest pause between one press or release and the next, in milliseconds.
const GAP_MS: u64 = 600;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Held {
    None,
    Command,
    Option,
    /// Any other modifier, or more than one at once.
    Other,
}

/// Counts the six steps: Command down, up, down, up, Option down, up.
pub struct Sequence {
    step: usize,
    last: u64,
}

impl Sequence {
    pub const fn new() -> Self {
        Self { step: 0, last: 0 }
    }

    /// A key press or click came in between: start again.
    pub fn reset(&mut self) {
        self.step = 0;
    }

    /// The held modifiers changed. True when the sequence is complete.
    pub fn change(&mut self, held: Held, now: u64) -> bool {
        const STEPS: [Held; 6] = [Held::Command, Held::None, Held::Command, Held::None, Held::Option, Held::None];
        if now.saturating_sub(self.last) > GAP_MS {
            self.step = 0;
        }
        self.last = now;
        if held != STEPS[self.step] {
            self.step = usize::from(held == Held::Command);
            return false;
        }
        self.step += 1;
        if self.step < STEPS.len() {
            return false;
        }
        self.step = 0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Held::{Command as C, None as N, Option as O, Other};
    use super::*;

    fn run(events: &[Held], gap: u64) -> bool {
        let mut s = Sequence::new();
        events.iter().enumerate().fold(false, |hit, (i, h)| s.change(*h, 1000 + i as u64 * gap) || hit)
    }

    #[test]
    fn sequence() {
        assert!(run(&[C, N, C, N, O, N], 100));
        assert!(!run(&[C, N, O, N], 100));
        assert!(!run(&[C, N, C, N, O, N], 700));
        assert!(!run(&[C, N, C, Other, C, N, O, N], 100));
    }

    #[test]
    fn a_key_in_between_cancels() {
        let mut s = Sequence::new();
        for h in [C, N, C] {
            s.change(h, 100);
        }
        s.reset();
        assert!(![N, O, N].iter().any(|h| s.change(*h, 100)));
    }
}
