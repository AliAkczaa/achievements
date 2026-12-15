//! The few Win32 calls the mod needs (no dependencies).
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use std::ffi::c_void;

pub type HANDLE = *mut c_void;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}
#[repr(C)]
pub struct BLENDFUNCTION {
    pub op: u8,
    pub flags: u8,
    pub alpha: u8,
    pub format: u8,
}
#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bit_count: u16,
    pub compression: u32,
    pub size_image: u32,
    pub xppm: i32,
    pub yppm: i32,
    pub clr_used: u32,
    pub clr_important: u32,
}
#[repr(C)]
pub struct WNDCLASSW {
    pub style: u32,
    pub wndproc: unsafe extern "system" fn(HANDLE, u32, usize, isize) -> isize,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: HANDLE,
    pub icon: HANDLE,
    pub cursor: HANDLE,
    pub background: HANDLE,
    pub menu_name: *const u16,
    pub class_name: *const u16,
}
#[repr(C)]
pub struct MSG {
    pub hwnd: HANDLE,
    pub message: u32,
    pub wparam: usize,
    pub lparam: isize,
    pub time: u32,
    pub pt: POINT,
    pub private: u32,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct XINPUT_STATE {
    pub packet: u32,
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct MEMORY_BASIC_INFORMATION {
    pub base: usize,
    pub allocation_base: usize,
    pub allocation_protect: u32,
    pub partition: u16,
    pub region_size: usize,
    pub state: u32,
    pub protect: u32,
    pub kind: u32,
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(c: *const WNDCLASSW) -> u16;
    pub fn DefWindowProcW(h: HANDLE, m: u32, w: usize, l: isize) -> isize;
    pub fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HANDLE,
        menu: HANDLE,
        inst: HANDLE,
        param: *mut c_void,
    ) -> HANDLE;
    pub fn ShowWindow(h: HANDLE, cmd: i32) -> i32;
    pub fn SetWindowPos(
        h: HANDLE,
        after: HANDLE,
        x: i32,
        y: i32,
        w: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    pub fn UpdateLayeredWindow(
        h: HANDLE,
        dst: HANDLE,
        pos: *const POINT,
        size: *const SIZE,
        src: HANDLE,
        src_pos: *const POINT,
        key: u32,
        blend: *const BLENDFUNCTION,
        flags: u32,
    ) -> i32;
    pub fn PeekMessageW(m: *mut MSG, h: HANDLE, min: u32, max: u32, remove: u32) -> i32;
    pub fn TranslateMessage(m: *const MSG) -> i32;
    pub fn DispatchMessageW(m: *const MSG) -> isize;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn EnumWindows(cb: unsafe extern "system" fn(HANDLE, isize) -> i32, l: isize) -> i32;
    pub fn GetWindowThreadProcessId(h: HANDLE, pid: *mut u32) -> u32;
    pub fn GetWindowLongPtrW(h: HANDLE, index: i32) -> isize;
    pub fn IsWindowVisible(h: HANDLE) -> i32;
    pub fn IsIconic(h: HANDLE) -> i32;
    pub fn GetClientRect(h: HANDLE, r: *mut RECT) -> i32;
    pub fn ClientToScreen(h: HANDLE, p: *mut POINT) -> i32;
    pub fn GetForegroundWindow() -> HANDLE;
    pub fn DrawTextW(dc: HANDLE, s: *const u16, n: i32, r: *mut RECT, fmt: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: HANDLE) -> HANDLE;
    pub fn CreateDIBSection(
        dc: HANDLE,
        bi: *const BITMAPINFOHEADER,
        usage: u32,
        bits: *mut *mut c_void,
        sec: HANDLE,
        off: u32,
    ) -> HANDLE;
    pub fn SelectObject(dc: HANDLE, o: HANDLE) -> HANDLE;
    pub fn DeleteObject(o: HANDLE) -> i32;
    pub fn DeleteDC(dc: HANDLE) -> i32;
    pub fn CreateFontW(
        h: i32,
        w: i32,
        esc: i32,
        orient: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        outp: u32,
        clipp: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> HANDLE;
    pub fn SetTextColor(dc: HANDLE, c: u32) -> u32;
    pub fn SetBkMode(dc: HANDLE, m: i32) -> i32;
    pub fn GdiFlush() -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn GetCurrentProcessId() -> u32;
    pub fn GetModuleHandleW(n: *const u16) -> HANDLE;
    pub fn GetModuleHandleExW(flags: u32, addr: *const u16, out: *mut HANDLE) -> i32;
    pub fn GetModuleFileNameW(m: HANDLE, name: *mut u16, size: u32) -> u32;
    pub fn LoadLibraryW(n: *const u16) -> HANDLE;
    pub fn GetProcAddress(m: HANDLE, n: *const u8) -> *mut c_void;
    pub fn K32EnumProcessModules(p: HANDLE, m: *mut HANDLE, cb: u32, needed: *mut u32) -> i32;
    pub fn K32GetModuleBaseNameW(p: HANDLE, m: HANDLE, name: *mut u16, size: u32) -> u32;
    pub fn VirtualProtect(a: *mut c_void, size: usize, new: u32, old: *mut u32) -> i32;
    pub fn VirtualQuery(a: *const c_void, info: *mut MEMORY_BASIC_INFORMATION, len: usize)
        -> usize;
    pub fn ReadProcessMemory(
        p: HANDLE,
        addr: *const c_void,
        buf: *mut c_void,
        size: usize,
        read: *mut usize,
    ) -> i32;
    pub fn FlushInstructionCache(p: HANDLE, addr: *const c_void, size: usize) -> i32;
    pub fn GetUserPreferredUILanguages(
        flags: u32,
        count: *mut u32,
        buf: *mut u16,
        size: *mut u32,
    ) -> i32;
    pub fn CreateThread(
        attrs: *mut c_void,
        stack_size: usize,
        start: Option<unsafe extern "system" fn(*mut c_void) -> u32>,
        arg: *mut c_void,
        flags: u32,
        thread_id: *mut u32,
    ) -> HANDLE;
    pub fn CloseHandle(h: HANDLE) -> i32;
    pub fn CreateMutexW(attrs: *mut c_void, initial_owner: i32, name: *const u16) -> HANDLE;
    pub fn WaitForSingleObject(h: HANDLE, milliseconds: u32) -> u32;
    pub fn ReleaseMutex(h: HANDLE) -> i32;
}
#[link(name = "winmm")]
extern "system" {
    pub fn PlaySoundW(s: *const u16, m: HANDLE, flags: u32) -> i32;
}
#[link(name = "bcrypt")]
extern "system" {
    pub fn BCryptOpenAlgorithmProvider(
        algorithm: *mut HANDLE,
        name: *const u16,
        implementation: *const u16,
        flags: u32,
    ) -> i32;
    pub fn BCryptHash(
        algorithm: HANDLE,
        secret: *const u8,
        secret_len: u32,
        input: *mut u8,
        input_len: u32,
        output: *mut u8,
        output_len: u32,
    ) -> i32;
    pub fn BCryptCloseAlgorithmProvider(algorithm: HANDLE, flags: u32) -> i32;
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(w: &[u16]) -> String {
    let end = w.iter().position(|c| *c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..end])
}

/// `len` bytes of this process' memory at `addr`, or `None` where it is not readable.
pub fn read_memory(addr: usize, len: usize) -> Option<Vec<u8>> {
    if addr < 0x10000 || len == 0 {
        return None;
    }
    let mut buf = vec![0u8; len];
    let mut got = 0usize;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            addr as *const c_void,
            buf.as_mut_ptr().cast(),
            len,
            &mut got,
        )
    };
    (ok != 0 && got == len).then_some(buf)
}

/// The region `addr` lies in, when it is committed.
pub fn region(addr: usize) -> Option<MEMORY_BASIC_INFORMATION> {
    let mut m = MEMORY_BASIC_INFORMATION::default();
    let n = unsafe {
        VirtualQuery(
            addr as *const c_void,
            &mut m,
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    (n != 0 && m.state == 0x1000).then_some(m)
}

/// Whether `addr` is committed memory that can run.
pub fn executable(addr: usize) -> bool {
    region(addr).is_some_and(|m| m.protect & 0xf0 != 0 && m.protect & 0x100 == 0)
}

/// The system's display languages, most preferred first (`ru-RU`, `uk-UA`, ...).
pub fn ui_languages() -> Vec<String> {
    const MUI_LANGUAGE_NAME: u32 = 8;
    let (mut count, mut size) = (0u32, 0u32);
    unsafe {
        if GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            std::ptr::null_mut(),
            &mut size,
        ) == 0
            || size == 0
        {
            return Vec::new();
        }
        let mut buf = vec![0u16; size as usize];
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buf.as_mut_ptr(), &mut size)
            == 0
        {
            return Vec::new();
        }
        buf.split(|c| *c == 0)
            .filter(|s| !s.is_empty())
            .map(String::from_utf16_lossy)
            .collect()
    }
}

/// The folder this DLL was loaded from.
pub fn own_dir() -> Option<std::path::PathBuf> {
    const FROM_ADDRESS: u32 = 0x4;
    const UNCHANGED_REFCOUNT: u32 = 0x2;
    let mut m: HANDLE = std::ptr::null_mut();
    unsafe {
        if GetModuleHandleExW(
            FROM_ADDRESS | UNCHANGED_REFCOUNT,
            own_dir as *const () as *const u16,
            &mut m,
        ) == 0
        {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let n = GetModuleFileNameW(m, buf.as_mut_ptr(), buf.len() as u32) as usize;
        let p = std::path::PathBuf::from(String::from_utf16_lossy(&buf[..n]));
        p.parent().map(|d| d.to_path_buf())
    }
}
