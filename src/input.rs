//! Controller input normalization. Chords are evaluated per device; they are never assembled
//! from buttons reported by different physical controllers.
//!
//! The Sony HID report layouts are adapted from `src/input.rs` in SumoNoir Achievements 3.1.1,
//! Copyright (c) 2026 SumoNoir, MIT License. This implementation adds per-device edge handling,
//! baseline suppression, product/collection checks, and source arbitration for this DLL.

pub const MAX_DEVICES: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    #[default]
    Xbox,
    PlayStation,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceState {
    pub id: u64,
    pub source: Source,
    pub buttons: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    devices: [DeviceState; MAX_DEVICES],
    len: usize,
    analog_active: bool,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            devices: [DeviceState::default(); MAX_DEVICES],
            len: 0,
            analog_active: false,
        }
    }
}

impl Snapshot {
    pub fn push(&mut self, device: DeviceState) {
        if self.len == MAX_DEVICES || device.id == 0 {
            return;
        }
        if let Some(existing) = self.devices[..self.len]
            .iter_mut()
            .find(|existing| existing.id == device.id)
        {
            *existing = device;
            return;
        }
        self.devices[self.len] = device;
        self.len += 1;
        self.analog_active |= device.buttons != 0;
    }

    pub fn holds(&self, mask: u16) -> bool {
        mask != 0
            && self.devices[..self.len]
                .iter()
                .any(|d| d.buttons & mask == mask)
    }

    pub fn has_activity(&self) -> bool {
        self.analog_active || self.devices[..self.len].iter().any(|d| d.buttons != 0)
    }

    #[cfg(any(windows, test))]
    fn set_analog_active(&mut self, active: bool) {
        self.analog_active |= active;
    }

    /// Produces one logical rising edge if any single device now holds the complete action.
    /// Comparing the action predicate (rather than OR-ing button states) also collapses a
    /// simultaneous HID/XInput mirror into one UI action.
    pub fn pressed(&self, previous: &Self, mask: u16) -> bool {
        self.holds(mask)
            && !previous.holds(mask)
            && self.devices[..self.len].iter().any(|current| {
                current.buttons & mask == mask
                    && previous.devices[..previous.len]
                        .iter()
                        .any(|old| old.id == current.id)
            })
    }

    pub fn new_input_source(&self, previous: &Self) -> Option<Source> {
        let mut xbox = false;
        for current in &self.devices[..self.len] {
            let Some(old) = previous.devices[..previous.len]
                .iter()
                .find(|old| old.id == current.id)
            else {
                // A just-connected device with a button already held establishes a baseline;
                // it does not count as a fresh user action.
                continue;
            };
            if current.buttons & !old.buttons != 0 {
                if current.source == Source::PlayStation {
                    return Some(Source::PlayStation);
                }
                // If the same logical button is already held through native Sony HID, prefer
                // that physical-device report over a Steam/DS4Windows XInput mirror.
                let edge = current.buttons & !old.buttons;
                let mirrored_ps = self.devices[..self.len]
                    .iter()
                    .any(|d| d.source == Source::PlayStation && d.buttons & edge != 0)
                    || previous.devices[..previous.len]
                        .iter()
                        .any(|d| d.source == Source::PlayStation && d.buttons & edge != 0);
                xbox |= !mirrored_ps;
            }
        }
        xbox.then_some(Source::Xbox)
    }
}

/// Initial key-repeat delay and repeat period for list navigation. The caller supplies one
/// monotonic timestamp shared by directions; a released direction resets immediately.
#[derive(Default)]
pub struct NavigationRepeat {
    held: bool,
    next_ms: u64,
}

impl NavigationRepeat {
    pub fn update(&mut self, down: bool, now_ms: u64) -> bool {
        const INITIAL_DELAY_MS: u64 = 360;
        const REPEAT_MS: u64 = 95;
        if !down {
            self.held = false;
            return false;
        }
        if !self.held {
            self.held = true;
            self.next_ms = now_ms.saturating_add(INITIAL_DELAY_MS);
            return true;
        }
        if now_ms >= self.next_ms {
            self.next_ms = now_ms.saturating_add(REPEAT_MS);
            return true;
        }
        false
    }
}

/// Sony HID products supported by the report parser below.
pub fn is_playstation(vendor: u16, product: u16) -> bool {
    vendor == 0x054c && matches!(product, 0x05c4 | 0x09cc | 0x0ce6 | 0x0df2)
}

/// Decode one DualSense/Edge or DualShock 4 input report to the same button bits as XInput.
/// Offsets follow the MIT-licensed SumoNoir Achievements 3.1.1 parser; short and unknown reports
/// are rejected before indexing. A report ID plus device product selects the transport layout.
pub fn ps_buttons(product: u16, report: &[u8]) -> Option<u16> {
    if !matches!(product, 0x05c4 | 0x09cc | 0x0ce6 | 0x0df2) {
        return None;
    }
    let dualsense = matches!(product, 0x0ce6 | 0x0df2);
    let at = match (report.first()?, report.len()) {
        (0x01, n) if dualsense && n >= 64 => 8,
        (0x01, _) => 5,
        (0x31, _) if dualsense => 9,
        (0x11, _) if !dualsense => 7,
        _ => return None,
    };
    let (b0, b1, b2) = (*report.get(at)?, *report.get(at + 1)?, *report.get(at + 2)?);
    const UP: u16 = 0x0001;
    const DOWN: u16 = 0x0002;
    const LEFT: u16 = 0x0004;
    const RIGHT: u16 = 0x0008;
    const LB: u16 = 0x0100;
    const RB: u16 = 0x0200;
    const HOME: u16 = 0x0400;
    const TOUCHPAD: u16 = 0x0800;
    const A: u16 = 0x1000;
    const B: u16 = 0x2000;
    const X: u16 = 0x4000;
    const Y: u16 = 0x8000;
    let hat = [
        UP,
        UP | RIGHT,
        RIGHT,
        RIGHT | DOWN,
        DOWN,
        DOWN | LEFT,
        LEFT,
        LEFT | UP,
    ];
    let mut buttons = hat.get((b0 & 0x0f) as usize).copied().unwrap_or(0);
    for (bit, mapped) in [(0x10, X), (0x20, A), (0x40, B), (0x80, Y)] {
        if b0 & bit != 0 {
            buttons |= mapped;
        }
    }
    for (bit, mapped) in [
        (0x01, LB),
        (0x02, RB),
        (0x10, 0x0020), // Back / Share
        (0x20, 0x0010), // Start / Options
        (0x40, 0x0040), // L3
        (0x80, 0x0080), // R3
    ] {
        if b1 & bit != 0 {
            buttons |= mapped;
        }
    }
    if b2 & 0x01 != 0 {
        buttons |= HOME;
    }
    if b2 & 0x02 != 0 {
        buttons |= TOUCHPAD;
    }
    Some(buttons)
}

#[cfg(windows)]
pub use windows::Pads;

#[cfg(windows)]
mod windows {
    use super::{is_playstation, ps_buttons, DeviceState, Snapshot, Source};
    use crate::win::{wide, HANDLE, XINPUT_STATE};
    use std::collections::BTreeMap;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex, OnceLock};
    use std::time::{Duration, Instant};

    type GetState = unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32;

    static INPUT_EPOCH: OnceLock<Instant> = OnceLock::new();
    const MAX_REPORT: usize = 128;
    const REPORT_STALE_MS: u64 = 500;

    struct PsState {
        bits: AtomicU32,
        last_report_ms: AtomicU64,
        alive: AtomicBool,
    }

    impl PsState {
        fn buttons(&self) -> u16 {
            let now = INPUT_EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64;
            let last = self.last_report_ms.load(Ordering::Acquire);
            if !self.alive.load(Ordering::Acquire)
                || last == 0
                || now.saturating_sub(last) > REPORT_STALE_MS
            {
                0
            } else {
                self.bits.load(Ordering::Acquire) as u16
            }
        }
    }

    /// XInput polling stays in the existing UI thread. Direct PlayStation HID reports are read
    /// by one blocking worker per supported gamepad so idle reports never make the UI poll slower.
    pub struct Pads {
        xinput: Option<GetState>,
        ps: Arc<Mutex<BTreeMap<Vec<u16>, Arc<PsState>>>>,
    }

    impl Pads {
        pub fn start() -> Self {
            let xinput = unsafe {
                let module = crate::win::LoadLibraryW(wide("xinput1_4.dll").as_ptr());
                let address = if module.is_null() {
                    std::ptr::null_mut()
                } else {
                    crate::win::GetProcAddress(module, c"XInputGetState".as_ptr().cast())
                };
                (!address.is_null()).then(|| std::mem::transmute::<*mut c_void, GetState>(address))
            };
            let ps = Arc::new(Mutex::new(BTreeMap::new()));
            let watch = ps.clone();
            let _ = std::thread::Builder::new()
                .name("achievements-hid-scan".into())
                .spawn(move || loop {
                    scan(&watch);
                    std::thread::sleep(Duration::from_secs(2));
                });
            Self { xinput, ps }
        }

        pub fn snapshot(&mut self, focused: bool) -> Snapshot {
            let mut out = Snapshot::default();
            if focused {
                if let Some(get) = self.xinput {
                    for slot in 0..4 {
                        let mut state = XINPUT_STATE::default();
                        if unsafe { get(slot, &mut state) } == 0 {
                            // The fixed IDs track XInput user slots, not the combined button mask.
                            out.push(DeviceState {
                                id: slot as u64 + 1,
                                source: Source::Xbox,
                                buttons: state.buttons,
                            });
                            const STICK_DEADZONE: i16 = 7849;
                            const TRIGGER_DEADZONE: u8 = 30;
                            out.set_analog_active(
                                (state.lx as i32).abs() > STICK_DEADZONE as i32
                                    || (state.ly as i32).abs() > STICK_DEADZONE as i32
                                    || (state.rx as i32).abs() > STICK_DEADZONE as i32
                                    || (state.ry as i32).abs() > STICK_DEADZONE as i32
                                    || state.lt > TRIGGER_DEADZONE
                                    || state.rt > TRIGGER_DEADZONE,
                            );
                        }
                    }
                }
                if let Ok(devices) = self.ps.lock() {
                    for (path, state) in devices.iter().take(4) {
                        out.push(DeviceState {
                            id: hid_id(path),
                            source: Source::PlayStation,
                            buttons: state.buttons(),
                        });
                    }
                }
            }
            out
        }
    }

    fn hid_id(path: &[u16]) -> u64 {
        // A stable per-process identity for matching previous/current snapshots. Keep the high
        // namespace separate from XInput user slots.
        let hash = path.iter().fold(0xcbf29ce484222325u64, |h, c| {
            (h ^ u64::from(*c)).wrapping_mul(0x100000001b3)
        });
        hash | (1u64 << 63)
    }

    fn is_supported_path(path: &[u16]) -> bool {
        let text = String::from_utf16_lossy(path).to_ascii_lowercase();
        text.contains("vid_054c")
            && ["pid_05c4", "pid_09cc", "pid_0ce6", "pid_0df2"]
                .iter()
                .any(|id| text.contains(id))
    }

    fn scan(open: &Arc<Mutex<BTreeMap<Vec<u16>, Arc<PsState>>>>) {
        if let Ok(mut devices) = open.lock() {
            devices.retain(|_, state| state.alive.load(Ordering::Acquire));
        } else {
            return;
        }
        for path in hid_paths() {
            if !is_supported_path(&path) {
                continue;
            }
            if open
                .lock()
                .map_or(true, |devices| devices.contains_key(&path))
            {
                continue;
            }
            let handle = unsafe {
                CreateFileW(
                    path.as_ptr(),
                    GENERIC_READ,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null_mut(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                )
            };
            if handle == INVALID_HANDLE_VALUE {
                continue;
            }
            let mut attributes = HiddAttributes {
                size: std::mem::size_of::<HiddAttributes>() as u32,
                ..Default::default()
            };
            let supported = unsafe {
                HidD_GetAttributes(handle, &mut attributes) != 0
                    && is_playstation(attributes.vendor, attributes.product)
                    && is_gamepad_collection(handle)
            };
            if !supported {
                unsafe { CloseHandle(handle) };
                continue;
            }
            crate::runtime::log(&format!(
                "native-ps-hid-connected:{:04x}:{:04x}",
                attributes.vendor, attributes.product
            ));

            let state = Arc::new(PsState {
                bits: AtomicU32::new(0),
                last_report_ms: AtomicU64::new(0),
                alive: AtomicBool::new(true),
            });
            let Ok(mut devices) = open.lock() else {
                unsafe { CloseHandle(handle) };
                continue;
            };
            if devices.contains_key(&path) {
                unsafe { CloseHandle(handle) };
                continue;
            }
            devices.insert(path.clone(), state.clone());
            drop(devices);

            let product = attributes.product;
            let reader_state = state.clone();
            let raw_handle = handle as usize;
            let worker = std::thread::Builder::new()
                .name("achievements-ps-input".into())
                .spawn(move || read_reports(raw_handle as HANDLE, product, reader_state));
            if worker.is_err() {
                state.alive.store(false, Ordering::Release);
                unsafe { CloseHandle(handle) };
            }
        }
    }

    fn read_reports(handle: HANDLE, product: u16, state: Arc<PsState>) {
        let mut report = [0u8; MAX_REPORT];
        loop {
            let mut read = 0u32;
            if unsafe {
                ReadFile(
                    handle,
                    report.as_mut_ptr().cast(),
                    report.len() as u32,
                    &mut read,
                    std::ptr::null_mut(),
                )
            } == 0
            {
                break;
            }
            if read == 0 {
                break;
            }
            let Some(buttons) = ps_buttons(product, &report[..(read as usize).min(report.len())])
            else {
                continue;
            };
            state.bits.store(u32::from(buttons), Ordering::Release);
            state.last_report_ms.store(
                INPUT_EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64,
                Ordering::Release,
            );
        }
        state.bits.store(0, Ordering::Release);
        state.alive.store(false, Ordering::Release);
        unsafe { CloseHandle(handle) };
        crate::runtime::log("native-ps-hid-disconnected");
    }

    fn is_gamepad_collection(handle: HANDLE) -> bool {
        let mut preparsed: *mut c_void = std::ptr::null_mut();
        if unsafe { HidD_GetPreparsedData(handle, &mut preparsed) } == 0 || preparsed.is_null() {
            return false;
        }
        let mut caps = HidpCaps::default();
        let status = unsafe { HidP_GetCaps(preparsed, &mut caps) };
        unsafe { HidD_FreePreparsedData(preparsed) };
        status >= 0
            && caps.usage_page == 1
            && matches!(caps.usage, 4 | 5)
            && (10..=MAX_REPORT as u16).contains(&caps.input_report_len)
    }

    fn hid_paths() -> Vec<Vec<u16>> {
        let mut out = Vec::new();
        unsafe {
            let mut guid = Guid::default();
            HidD_GetHidGuid(&mut guid);
            let set = SetupDiGetClassDevsW(
                &guid,
                std::ptr::null(),
                std::ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if set == INVALID_HANDLE_VALUE {
                return out;
            }
            let mut index = 0;
            loop {
                let mut interface = DeviceInterfaceData {
                    size: std::mem::size_of::<DeviceInterfaceData>() as u32,
                    ..Default::default()
                };
                if SetupDiEnumDeviceInterfaces(
                    set,
                    std::ptr::null_mut(),
                    &guid,
                    index,
                    &mut interface,
                ) == 0
                {
                    break;
                }
                index += 1;
                let mut required = 0u32;
                let _ = SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &interface,
                    std::ptr::null_mut(),
                    0,
                    &mut required,
                    std::ptr::null_mut(),
                );
                if !(8..=8192).contains(&required) {
                    continue;
                }
                let mut detail = vec![0u32; (required as usize).div_ceil(4)];
                detail[0] = if cfg!(target_pointer_width = "64") {
                    8
                } else {
                    6
                };
                if SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &interface,
                    detail.as_mut_ptr().cast(),
                    (detail.len() * 4) as u32,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                ) == 0
                {
                    continue;
                }
                let words = std::slice::from_raw_parts(
                    detail.as_ptr().cast::<u16>().add(2),
                    detail.len() * 2 - 2,
                );
                let Some(end) = words.iter().position(|c| *c == 0) else {
                    continue;
                };
                out.push(words[..=end].to_vec());
            }
            SetupDiDestroyDeviceInfoList(set);
        }
        out
    }

    #[repr(C)]
    #[derive(Default)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    #[derive(Default)]
    struct HiddAttributes {
        size: u32,
        vendor: u16,
        product: u16,
        version: u16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct HidpCaps {
        usage: u16,
        usage_page: u16,
        input_report_len: u16,
        output_report_len: u16,
        feature_report_len: u16,
        reserved: [u16; 17],
        link_collection_nodes: u16,
        input_button_caps: u16,
        input_value_caps: u16,
        input_data_indices: u16,
        output_button_caps: u16,
        output_value_caps: u16,
        output_data_indices: u16,
        feature_button_caps: u16,
        feature_value_caps: u16,
        feature_data_indices: u16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct DeviceInterfaceData {
        size: u32,
        class: Guid,
        flags: u32,
        reserved: usize,
    }

    const _: [(); 64] = [(); std::mem::size_of::<HidpCaps>()];
    const _: [(); 12] = [(); std::mem::size_of::<HiddAttributes>()];
    const _: [(); 32] = [(); std::mem::size_of::<DeviceInterfaceData>()];

    const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
    const GENERIC_READ: u32 = 0x8000_0000;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    const OPEN_EXISTING: u32 = 3;
    const DIGCF_PRESENT: u32 = 2;
    const DIGCF_DEVICEINTERFACE: u32 = 0x10;

    #[link(name = "hid")]
    extern "system" {
        fn HidD_GetHidGuid(guid: *mut Guid);
        fn HidD_GetAttributes(handle: HANDLE, attributes: *mut HiddAttributes) -> u8;
        fn HidD_GetPreparsedData(handle: HANDLE, data: *mut *mut c_void) -> u8;
        fn HidD_FreePreparsedData(data: *mut c_void) -> u8;
        fn HidP_GetCaps(data: *mut c_void, caps: *mut HidpCaps) -> i32;
    }

    #[link(name = "setupapi")]
    extern "system" {
        fn SetupDiGetClassDevsW(
            guid: *const Guid,
            enumerator: *const u16,
            parent: HANDLE,
            flags: u32,
        ) -> HANDLE;
        fn SetupDiEnumDeviceInterfaces(
            set: HANDLE,
            info: *mut c_void,
            guid: *const Guid,
            index: u32,
            data: *mut DeviceInterfaceData,
        ) -> i32;
        fn SetupDiGetDeviceInterfaceDetailW(
            set: HANDLE,
            data: *const DeviceInterfaceData,
            detail: *mut c_void,
            size: u32,
            required: *mut u32,
            info: *mut c_void,
        ) -> i32;
        fn SetupDiDestroyDeviceInfoList(set: HANDLE) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileW(
            path: *const u16,
            access: u32,
            share: u32,
            security: *mut c_void,
            creation: u32,
            flags: u32,
            template: HANDLE,
        ) -> HANDLE;
        fn ReadFile(
            handle: HANDLE,
            buffer: *mut c_void,
            bytes: u32,
            read: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
        fn CloseHandle(handle: HANDLE) -> i32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: u16 = 1;
    const DOWN: u16 = 2;
    const LB: u16 = 0x0100;
    const RB: u16 = 0x0200;
    const A: u16 = 0x1000;
    const X: u16 = 0x4000;
    const HOME: u16 = 0x0400;

    #[test]
    fn decodes_supported_playstation_report_formats() {
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        usb[8] = 0x20 | 4;
        usb[9] = 0x01;
        usb[10] = 0x01;
        assert_eq!(ps_buttons(0x0ce6, &usb), Some(A | LB | DOWN | HOME));

        let mut ds4_usb = [0u8; 64];
        ds4_usb[0] = 0x01;
        ds4_usb[5] = 0x20 | 4;
        ds4_usb[6] = 0x01;
        assert_eq!(ps_buttons(0x05c4, &ds4_usb), Some(A | LB | DOWN));

        let mut bluetooth = [0u8; 78];
        bluetooth[0] = 0x31;
        bluetooth[9] = 0x10 | 8;
        bluetooth[10] = 0x02;
        bluetooth[11] = 0x02;
        assert_eq!(ps_buttons(0x0df2, &bluetooth), Some(X | RB | 0x0800));

        let mut ds4 = [0u8; 78];
        ds4[0] = 0x11;
        ds4[7] = 0x80 | 7;
        ds4[8] = 0x02;
        ds4[9] = 0x02;
        assert_eq!(
            ps_buttons(0x05c4, &ds4),
            Some(0x8000 | RB | 0x0800 | UP | 0x0004)
        );
    }

    #[test]
    fn rejects_unknown_products_reports_and_truncated_data() {
        assert!(!is_playstation(0x045e, 0x0b13));
        assert!(is_playstation(0x054c, 0x0df2));
        assert_eq!(ps_buttons(0x0ce6, &[0x05, 1, 2]), None);
        assert_eq!(ps_buttons(0x7777, &[0x01; 64]), None);
        assert_eq!(ps_buttons(0x05c4, &[0x01, 0, 0, 0, 0, 0]), None);
    }

    #[test]
    fn chord_must_be_complete_on_one_device() {
        let mut current = Snapshot::default();
        current.push(DeviceState {
            id: 1,
            source: Source::Xbox,
            buttons: LB,
        });
        current.push(DeviceState {
            id: 2,
            source: Source::Xbox,
            buttons: RB | DOWN,
        });
        let mut previous = Snapshot::default();
        previous.push(DeviceState {
            id: 1,
            source: Source::Xbox,
            buttons: 0,
        });
        previous.push(DeviceState {
            id: 2,
            source: Source::Xbox,
            buttons: 0,
        });
        previous.push(DeviceState {
            id: 3,
            source: Source::PlayStation,
            buttons: 0,
        });
        assert!(!current.pressed(&previous, LB | RB | DOWN));

        current = previous;
        current.push(DeviceState {
            id: 3,
            source: Source::PlayStation,
            buttons: LB | RB | DOWN,
        });
        assert!(current.pressed(&previous, LB | RB | DOWN));
    }

    #[test]
    fn mirrored_hid_and_xinput_edge_triggers_one_action() {
        let mut previous = Snapshot::default();
        previous.push(DeviceState {
            id: 1,
            source: Source::Xbox,
            buttons: 0,
        });
        previous.push(DeviceState {
            id: 2,
            source: Source::PlayStation,
            buttons: 0,
        });
        let mut current = previous;
        current.push(DeviceState {
            id: 2,
            source: Source::PlayStation,
            buttons: A,
        });
        assert!(current.pressed(&previous, A));
        previous = current;

        // The mirrored report arrives on a later poll; the logical A predicate was already down.
        current.push(DeviceState {
            id: 1,
            source: Source::Xbox,
            buttons: A,
        });
        assert!(!current.pressed(&previous, A));
        assert_eq!(current.new_input_source(&previous), None);
    }

    #[test]
    fn newly_connected_held_controller_establishes_a_baseline() {
        let previous = Snapshot::default();
        let mut current = Snapshot::default();
        current.push(DeviceState {
            id: 7,
            source: Source::PlayStation,
            buttons: A,
        });
        assert!(!current.pressed(&previous, A));
        assert_eq!(current.new_input_source(&previous), None);
    }

    #[test]
    fn source_hints_prefer_native_ps_for_a_simultaneous_mirror() {
        let mut previous = Snapshot::default();
        previous.push(DeviceState {
            id: 1,
            source: Source::Xbox,
            buttons: 0,
        });
        previous.push(DeviceState {
            id: 2,
            source: Source::PlayStation,
            buttons: 0,
        });
        let mut current = previous;
        current.push(DeviceState {
            id: 1,
            source: Source::Xbox,
            buttons: A,
        });
        current.push(DeviceState {
            id: 2,
            source: Source::PlayStation,
            buttons: A,
        });
        assert_eq!(
            current.new_input_source(&previous),
            Some(Source::PlayStation)
        );
    }

    #[test]
    fn navigation_repeat_has_one_edge_then_delayed_repeats() {
        let mut repeat = NavigationRepeat::default();
        assert!(repeat.update(true, 100));
        assert!(!repeat.update(true, 459));
        assert!(repeat.update(true, 460));
        assert!(!repeat.update(true, 554));
        assert!(repeat.update(true, 555));
        assert!(!repeat.update(false, 556));
        assert!(repeat.update(true, 557));
    }

    #[test]
    fn release_guard_activity_includes_xinput_axes() {
        let mut snapshot = Snapshot::default();
        assert!(!snapshot.has_activity());
        snapshot.set_analog_active(true);
        assert!(snapshot.has_activity());
    }
}
