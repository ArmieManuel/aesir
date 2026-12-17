use parking_lot::{Mutex, MutexGuard};
use warp_core::channel::{Channel, ChannelConfig, ChannelState};

/// Serializes tests that mutate the process-global channel state.
static STATE_LOCK: Mutex<()> = Mutex::new(());

/// Holds the channel-state lock for the lifetime of the guard and restores the default channel
/// state on drop. `new` installs the Aesir config; `enabled` keeps the default (cloud-enabled)
/// config so enabled-phase assertions cannot race with a test that holds the Aesir state.
pub struct CloudDisabledGuard(#[allow(dead_code)] MutexGuard<'static, ()>);

impl CloudDisabledGuard {
    pub fn new() -> Self {
        let guard = STATE_LOCK.lock();
        ChannelState::set(ChannelState::new(Channel::Oss, ChannelConfig::aesir()));
        Self(guard)
    }
}

impl CloudDisabledGuard {
    /// Switches to the Aesir config while keeping the lock this guard already holds.
    pub fn disable(&self) {
        ChannelState::set(ChannelState::new(Channel::Oss, ChannelConfig::aesir()));
    }

    pub fn enabled() -> Self {
        let guard = STATE_LOCK.lock();
        ChannelState::set(ChannelState::init());
        Self(guard)
    }
}

impl Drop for CloudDisabledGuard {
    fn drop(&mut self) {
        ChannelState::set(ChannelState::init());
    }
}
