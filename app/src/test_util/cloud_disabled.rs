use parking_lot::{Mutex, MutexGuard};
use warp_core::channel::{Channel, ChannelConfig, ChannelState};

/// Serializes tests that mutate the process-global channel state.
static STATE_LOCK: Mutex<()> = Mutex::new(());

/// Installs the Aesir channel config for the lifetime of the guard and restores the default
/// channel state on drop.
pub struct CloudDisabledGuard(#[allow(dead_code)] MutexGuard<'static, ()>);

impl CloudDisabledGuard {
    pub fn new() -> Self {
        let guard = STATE_LOCK.lock();
        ChannelState::set(ChannelState::new(Channel::Oss, ChannelConfig::aesir()));
        Self(guard)
    }
}

impl Drop for CloudDisabledGuard {
    fn drop(&mut self) {
        ChannelState::set(ChannelState::init());
    }
}
