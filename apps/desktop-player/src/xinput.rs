//! Synchronous Windows boundary. No controller state is retained here.
use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};

#[allow(unsafe_code)]
pub(super) fn state(index: u32) -> Option<(u16, i16, i16, u8, u8)> {
    let mut state = XINPUT_STATE::default();
    // SAFETY: the foreground thread owns this aligned, initialized state.
    // XInput writes one XINPUT_STATE during the call, never retaining it.
    if unsafe { XInputGetState(index, &mut state) } != 0 {
        return None;
    }
    let pad = state.Gamepad;
    Some((
        pad.wButtons,
        pad.sThumbLX,
        pad.sThumbLY,
        pad.bRightTrigger,
        pad.bLeftTrigger,
    ))
}
