//! Narrow, best-effort input isolation for the compatibility runtime's own named IAT imports.
//! The approach adapts SumoNoir Achievements 3.1.1's input wrappers, but avoids process-wide
//! prologue patches and SDL export-table patching. The host executable's slots are changed only
//! when they still point at the expected loaded export; each change uses the checked atomic IAT
//! replacement in `hook.rs`.

#[derive(Default)]
pub struct ReleaseGuard {
    blocked: bool,
}

impl ReleaseGuard {
    /// Blocks while the list is focused/open and keeps blocking after close until polled input is
    /// released. Focus loss and disabled/unsupported isolation always fail open immediately.
    pub fn update(
        &mut self,
        enabled: bool,
        menu_open: bool,
        focused: bool,
        input_held: bool,
    ) -> bool {
        if !enabled || !focused {
            self.blocked = false;
        } else if menu_open {
            self.blocked = true;
        } else if !input_held {
            self.blocked = false;
        }
        self.blocked
    }
}

#[cfg(windows)]
mod windows {
    use crate::hook;
    use crate::pe;
    use crate::win::{self, XINPUT_STATE};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    type GetAsyncKeyState = unsafe extern "system" fn(i32) -> i16;
    type XInputGetState = unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32;
    type SdlGetGamepadButton = unsafe extern "C" fn(*mut c_void, i32) -> bool;
    type SdlGetGamepadAxis = unsafe extern "C" fn(*mut c_void, i32) -> i16;

    static INSTALL_ATTEMPTED: AtomicBool = AtomicBool::new(false);
    static AVAILABLE: AtomicBool = AtomicBool::new(false);
    static BLOCKED: AtomicBool = AtomicBool::new(false);
    static NEXT_KEYS: AtomicUsize = AtomicUsize::new(0);
    static NEXT_XINPUT: AtomicUsize = AtomicUsize::new(0);
    static NEXT_SDL_BUTTON: AtomicUsize = AtomicUsize::new(0);
    static NEXT_SDL_AXIS: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "system" fn get_async_key_state(vk: i32) -> i16 {
        let next: GetAsyncKeyState = std::mem::transmute(NEXT_KEYS.load(Ordering::Acquire));
        let state = next(vk);
        // Escape is intentionally never consumed by this overlay.
        if BLOCKED.load(Ordering::Acquire) && vk != 0x1b {
            0
        } else {
            state
        }
    }

    unsafe extern "system" fn xinput_get_state(slot: u32, state: *mut XINPUT_STATE) -> u32 {
        let next: XInputGetState = std::mem::transmute(NEXT_XINPUT.load(Ordering::Acquire));
        let result = next(slot, state);
        if result == 0 && !state.is_null() && BLOCKED.load(Ordering::Acquire) {
            let packet = (*state).packet;
            *state = XINPUT_STATE {
                packet,
                ..XINPUT_STATE::default()
            };
        }
        result
    }

    unsafe extern "C" fn sdl_get_gamepad_button(gamepad: *mut c_void, button: i32) -> bool {
        let next: SdlGetGamepadButton =
            std::mem::transmute(NEXT_SDL_BUTTON.load(Ordering::Acquire));
        let pressed = next(gamepad, button);
        pressed && !BLOCKED.load(Ordering::Acquire)
    }

    unsafe extern "C" fn sdl_get_gamepad_axis(gamepad: *mut c_void, axis: i32) -> i16 {
        let next: SdlGetGamepadAxis = std::mem::transmute(NEXT_SDL_AXIS.load(Ordering::Acquire));
        let value = next(gamepad, axis);
        if BLOCKED.load(Ordering::Acquire) {
            0
        } else {
            value
        }
    }

    fn loaded_export(dll: &str, name: &'static [u8]) -> Option<usize> {
        let module = unsafe { win::GetModuleHandleW(win::wide(dll).as_ptr()) };
        if module.is_null() {
            return None;
        }
        let address = unsafe { win::GetProcAddress(module, name.as_ptr().cast()) };
        (!address.is_null()).then_some(address as usize)
    }

    fn hook_host_import(
        image_base: usize,
        dll: &str,
        api: &str,
        api_c: &'static [u8],
        replacement: usize,
        next: &AtomicUsize,
        log: &dyn Fn(&str),
    ) -> bool {
        let reader = |rva: u32, len: usize| {
            image_base
                .checked_add(rva as usize)
                .and_then(|address| win::read_memory(address, len))
        };
        let Some(Some(rva)) =
            pe::import_slots(&reader, dll, &[api]).and_then(|slots| slots.into_iter().next())
        else {
            return false;
        };
        let Some(slot) = image_base.checked_add(rva as usize) else {
            log("input-isolation: IAT slot address overflow; skipped");
            return false;
        };
        let Some(original) = hook::read_slot(slot) else {
            log("input-isolation: IAT slot unreadable; skipped");
            return false;
        };
        let Some(expected) = loaded_export(dll, api_c) else {
            log("input-isolation: expected input export is not loaded; skipped");
            return false;
        };
        if original != expected || !win::executable(original) {
            log("input-isolation: IAT target differs from the expected export; conflict skipped");
            return false;
        }

        let current = next.load(Ordering::Acquire);
        if current != 0 && current != original {
            log("input-isolation: multiple input export targets differ; extra slot skipped");
            return false;
        }
        // Publish the original callable before making the wrapper reachable (avoids the SDL
        // first-call race reported in Kerosene's LARP notes).
        if current == 0
            && next
                .compare_exchange(0, original, Ordering::AcqRel, Ordering::Acquire)
                .is_err()
        {
            log("input-isolation: original target changed concurrently; slot skipped");
            return false;
        }
        match unsafe { hook::replace_slot(slot, image_base, original, replacement) } {
            Ok(()) => {
                log(&format!(
                    "input-isolation: {dll}!{api} isolated through host IAT"
                ));
                true
            }
            Err(error) => {
                // replace_slot performs an atomic compare-exchange and restores page protection;
                // if a failed rollback left the wrapper live, preserve its original pointer.
                if hook::read_slot(slot) == Some(replacement) {
                    log(&format!(
                        "input-isolation: {dll}!{api} active after rollback warning: {error}"
                    ));
                    true
                } else {
                    if current == 0 {
                        next.store(0, Ordering::Release);
                    }
                    log(&format!(
                        "input-isolation: {dll}!{api} not installed: {error}"
                    ));
                    false
                }
            }
        }
    }

    /// Install only against the compatibility host executable (the process image). No module
    /// scan, prologue patch, SDL dispatch-table patch, system-wide hook, or additional thread.
    pub fn install(log: &dyn Fn(&str)) -> bool {
        if INSTALL_ATTEMPTED.swap(true, Ordering::AcqRel) {
            return AVAILABLE.load(Ordering::Acquire);
        }
        let image_base = unsafe { win::GetModuleHandleW(std::ptr::null()) } as usize;
        if image_base == 0 {
            log("input-isolation: host executable unavailable; fail-open");
            return false;
        }
        let mut installed = 0usize;
        installed += usize::from(hook_host_import(
            image_base,
            "user32.dll",
            "GetAsyncKeyState",
            c"GetAsyncKeyState".to_bytes_with_nul(),
            get_async_key_state as *const () as usize,
            &NEXT_KEYS,
            log,
        ));
        for dll in ["xinput1_4.dll", "xinput1_3.dll", "xinput9_1_0.dll"] {
            installed += usize::from(hook_host_import(
                image_base,
                dll,
                "XInputGetState",
                c"XInputGetState".to_bytes_with_nul(),
                xinput_get_state as *const () as usize,
                &NEXT_XINPUT,
                log,
            ));
        }
        installed += usize::from(hook_host_import(
            image_base,
            "SDL3.dll",
            "SDL_GetGamepadButton",
            c"SDL_GetGamepadButton".to_bytes_with_nul(),
            sdl_get_gamepad_button as *const () as usize,
            &NEXT_SDL_BUTTON,
            log,
        ));
        installed += usize::from(hook_host_import(
            image_base,
            "SDL3.dll",
            "SDL_GetGamepadAxis",
            c"SDL_GetGamepadAxis".to_bytes_with_nul(),
            sdl_get_gamepad_axis as *const () as usize,
            &NEXT_SDL_AXIS,
            log,
        ));
        AVAILABLE.store(installed != 0, Ordering::Release);
        if installed == 0 {
            log("input-isolation: no supported host IAT imports found; input remains unblocked");
        } else {
            log(&format!(
                "input-isolation: installed {installed} checked host IAT hook(s)"
            ));
        }
        installed != 0
    }

    pub fn set_blocked(blocked: bool) {
        BLOCKED.store(
            blocked && AVAILABLE.load(Ordering::Acquire),
            Ordering::Release,
        );
    }
}

#[cfg(windows)]
pub use windows::{install, set_blocked};

#[cfg(test)]
mod tests {
    use super::ReleaseGuard;

    #[test]
    fn opening_blocks_and_close_waits_for_release() {
        let mut state = ReleaseGuard::default();
        assert!(state.update(true, true, true, false));
        assert!(state.update(true, false, true, true));
        assert!(!state.update(true, false, true, false));
    }

    #[test]
    fn focus_loss_and_disable_fail_open_without_stale_guard() {
        let mut state = ReleaseGuard::default();
        assert!(state.update(true, true, true, true));
        assert!(!state.update(true, true, false, true));
        assert!(!state.update(true, false, true, true));
        assert!(state.update(true, true, true, true));
        assert!(!state.update(false, true, true, true));
    }
}
