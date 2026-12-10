// Truy vấn hệ thống: màn hình, cửa sổ, CPU/RAM, giờ, registry (chỉ HKCU, không cần admin).

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::{
    GetLocalTime, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// (vùng làm việc - trừ taskbar, toàn màn hình) của màn hình chứa điểm (x, y).
pub fn monitor_at(x: i32, y: i32) -> (RECT, RECT) {
    unsafe {
        let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        (mi.rcWork, mi.rcMonitor)
    }
}

pub fn cursor_pos() -> POINT {
    let mut pt = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut pt) };
    pt
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn is_shell_class(cls: &str) -> bool {
    cls.starts_with("StickDuel") || cls.starts_with("DesktopCat") || cls.starts_with("DesktopPet")
        || matches!(
            cls,
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        )
}

/// Một cửa sổ đang hiện. `platform` = có thể đứng lên mép trên của nó.
#[derive(Clone, Copy)]
pub struct Plat {
    pub hwnd: HWND,
    pub rect: RECT,
    pub platform: bool,
}

unsafe extern "system" fn enum_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
    let list = &mut *(lp as *mut Vec<Plat>);
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if ex & WS_EX_TRANSPARENT != 0 {
        return 1; // overlay trong suốt (NVIDIA, v.v.)
    }
    let mut cloaked: u32 = 0;
    DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED as u32,
        &mut cloaked as *mut u32 as *mut c_void,
        size_of::<u32>() as u32,
    );
    if cloaked != 0 {
        return 1;
    }
    if is_shell_class(&class_name(hwnd)) {
        return 1;
    }
    let mut r: RECT = zeroed();
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS as u32,
        &mut r as *mut RECT as *mut c_void,
        size_of::<RECT>() as u32,
    ) != 0
    {
        GetWindowRect(hwnd, &mut r);
    }
    if r.right - r.left < 120 || r.bottom - r.top < 60 {
        return 1;
    }
    let platform = ex & WS_EX_TOOLWINDOW == 0 && ex & WS_EX_TOPMOST == 0;
    list.push(Plat {
        hwnd,
        rect: r,
        platform,
    });
    1
}

/// Danh sách cửa sổ theo thứ tự z (trên cùng trước).
pub fn enum_windows() -> Vec<Plat> {
    let mut list: Vec<Plat> = Vec::new();
    unsafe {
        EnumWindows(Some(enum_cb), &mut list as *mut Vec<Plat> as LPARAM);
    }
    list
}

/// Mép trên của cửa sổ thứ `i` tại hoành độ `x` có đứng được không
/// (là platform, không bị cửa sổ khác che, không sát mép trên màn hình).
pub fn plat_ok(plats: &[Plat], i: usize, x: f32, area: &RECT) -> bool {
    let p = &plats[i];
    let r = p.rect;
    if !p.platform || x < (r.left + 4) as f32 || x > (r.right - 4) as f32 {
        return false;
    }
    if r.top <= area.top + 10 || r.top >= area.bottom - 10 {
        return false;
    }
    let (xi, yi) = (x as i32, r.top + 2);
    !plats[..i]
        .iter()
        .any(|o| xi >= o.rect.left && xi < o.rect.right && yi >= o.rect.top && yi < o.rect.bottom)
}

/// Cửa sổ đang focus có phủ kín màn hình không (game / video toàn màn hình).
pub fn foreground_fullscreen() -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() || is_shell_class(&class_name(fg)) {
            return false;
        }
        let style = GetWindowLongW(fg, GWL_STYLE) as u32;
        if style & WS_CAPTION == WS_CAPTION {
            return false; // cửa sổ phóng to bình thường
        }
        let mut r: RECT = zeroed();
        GetWindowRect(fg, &mut r);
        let (_, mon) = monitor_at((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        r.left <= mon.left && r.top <= mon.top && r.right >= mon.right && r.bottom >= mon.bottom
    }
}

pub struct Cpu {
    last: Option<(u64, u64, u64)>,
}

fn ft(f: FILETIME) -> u64 {
    ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
}

impl Cpu {
    pub fn new() -> Self {
        Cpu { last: None }
    }

    /// Tỉ lệ CPU dùng (0..1) kể từ lần gọi trước.
    pub fn sample(&mut self) -> f32 {
        unsafe {
            let (mut i, mut k, mut u): (FILETIME, FILETIME, FILETIME) =
                (zeroed(), zeroed(), zeroed());
            GetSystemTimes(&mut i, &mut k, &mut u);
            let cur = (ft(i), ft(k), ft(u));
            let load = match self.last {
                Some(l) => {
                    let idle = cur.0.wrapping_sub(l.0);
                    let total = cur.1.wrapping_sub(l.1) + cur.2.wrapping_sub(l.2);
                    if total > 0 {
                        1.0 - idle as f32 / total as f32
                    } else {
                        0.0
                    }
                }
                None => 0.0,
            };
            self.last = Some(cur);
            load.clamp(0.0, 1.0)
        }
    }
}

pub fn ram_load() -> f32 {
    unsafe {
        let mut ms: MEMORYSTATUSEX = zeroed();
        ms.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut ms);
        ms.dwMemoryLoad as f32 / 100.0
    }
}

/// Ngày giờ địa phương. `wday`: 0 = Chủ nhật, 1 = thứ Hai ... 6 = thứ Bảy.
#[derive(Clone, Copy)]
pub struct Now {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub wday: i32,
    pub hour: i32,
    pub minute: i32,
}

impl Now {
    /// Số ngày kể từ 1970-01-01 (để so sánh ngày, ví dụ với Tết).
    pub fn days(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }
    /// Mã ngày dạng yyyymmdd.
    pub fn ymd(&self) -> u32 {
        (self.year * 10000 + self.month * 100 + self.day) as u32
    }
}

pub fn days_from_civil(y: i32, m: i32, d: i32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn now() -> Now {
    unsafe {
        let mut st: SYSTEMTIME = zeroed();
        GetLocalTime(&mut st);
        Now {
            year: st.wYear as i32,
            month: st.wMonth as i32,
            day: st.wDay as i32,
            wday: st.wDayOfWeek as i32,
            hour: st.wHour as i32,
            minute: st.wMinute as i32,
        }
    }
}

/// Mùng 1 Tết Âm lịch các năm tới (năm, tháng, ngày dương lịch).
const TET: [(i32, i32, i32); 8] = [
    (2026, 2, 17),
    (2027, 2, 6),
    (2028, 1, 26),
    (2029, 2, 13),
    (2030, 2, 3),
    (2031, 1, 23),
    (2032, 2, 11),
    (2033, 1, 31),
];

/// Đang trong dịp Tết (từ 30 Tết tới mùng 5).
pub fn is_tet(n: &Now) -> bool {
    let d = n.days();
    TET.iter().any(|&(y, m, dd)| {
        let t = days_from_civil(y, m, dd);
        d >= t - 1 && d <= t + 4
    })
}

/// Pin: (đang cắm sạc, phần trăm pin) hoặc None nếu máy không có pin.
pub fn battery() -> Option<(bool, u8)> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    unsafe {
        let mut ps: SYSTEM_POWER_STATUS = zeroed();
        if GetSystemPowerStatus(&mut ps) == 0 {
            return None;
        }
        // 128 = không có pin, 255 = không rõ.
        if ps.BatteryFlag == 128 || ps.BatteryFlag == 255 || ps.BatteryLifePercent > 100 {
            return None;
        }
        Some((ps.ACLineStatus == 1, ps.BatteryLifePercent))
    }
}

/// Mở một file bằng chương trình mặc định (ví dụ Notepad cho .txt).
pub fn open_file(path: &str) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let verb = wide("open");
    let p = wide(path);
    unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            p.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Thư mục dữ liệu của app: %LOCALAPPDATA%\DesktopCat (tạo nếu chưa có).
pub fn data_dir() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("StickDuel");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn local_time() -> (i32, i32) {
    unsafe {
        let mut st: SYSTEMTIME = zeroed();
        GetLocalTime(&mut st);
        (st.wHour as i32, st.wMinute as i32)
    }
}

// ---------- Registry (HKCU) ----------

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_NAME: &str = "StickDuel";
const APP_KEY: &str = "Software\\StickDuel";

fn exe_path() -> String {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
    String::from_utf16_lossy(&buf[..n as usize])
}

pub fn autostart_enabled() -> bool {
    unsafe {
        let mut hk: HKEY = null_mut();
        let key = wide(RUN_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, key.as_ptr(), 0, KEY_READ, &mut hk) != ERROR_SUCCESS {
            return false;
        }
        let name = wide(RUN_NAME);
        let r = RegQueryValueExW(
            hk,
            name.as_ptr(),
            null(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        RegCloseKey(hk);
        r == ERROR_SUCCESS
    }
}

pub fn set_autostart(on: bool) {
    unsafe {
        let mut hk: HKEY = null_mut();
        let key = wide(RUN_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, key.as_ptr(), 0, KEY_SET_VALUE, &mut hk)
            != ERROR_SUCCESS
        {
            return;
        }
        let name = wide(RUN_NAME);
        if on {
            let data = wide(&format!("\"{}\"", exe_path()));
            RegSetValueExW(
                hk,
                name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            );
        } else {
            RegDeleteValueW(hk, name.as_ptr());
        }
        RegCloseKey(hk);
    }
}

pub fn get_setting(name: &str, default: u32) -> u32 {
    unsafe {
        let key = wide(APP_KEY);
        let n = wide(name);
        let mut v: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        let r = RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            n.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            &mut v as *mut u32 as *mut c_void,
            &mut size,
        );
        if r == ERROR_SUCCESS {
            v
        } else {
            default
        }
    }
}

pub fn set_setting(name: &str, value: u32) {
    unsafe {
        let key = wide(APP_KEY);
        let n = wide(name);
        let mut hk: HKEY = null_mut();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            0,
            null(),
            REG_OPTION_NON_VOLATILE,
            KEY_READ | KEY_WRITE,
            null(),
            &mut hk,
            null_mut(),
        ) != ERROR_SUCCESS
        {
            return;
        }
        RegSetValueExW(
            hk,
            n.as_ptr(),
            0,
            REG_DWORD,
            &value as *const u32 as *const u8,
            size_of::<u32>() as u32,
        );
        RegCloseKey(hk);
    }
}

// ---------- Bitmap ----------

/// Tạo DIB 32-bit top-down, trả về (bitmap, con trỏ pixel).
pub unsafe fn create_dib(w: i32, h: i32) -> (HBITMAP, *mut u32) {
    let mut bmi: BITMAPINFO = zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    let mut bits: *mut c_void = null_mut();
    let bmp = CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    (bmp, bits as *mut u32)
}

/// Băm nhanh nội dung khung hình (để bỏ qua lần vẽ lại giống hệt).
pub fn frame_hash(buf: &[u32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &p in buf {
        h = (h ^ p as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Đẩy khung hình lên cửa sổ layered, nhưng chỉ khi cần:
/// nội dung đổi -> tải lại ảnh; chỉ vị trí đổi -> chỉ dời cửa sổ; không đổi gì -> bỏ qua.
/// `last` = (băm, x, y) của lần trước.
pub fn present(hwnd: HWND, dc: HDC, x: i32, y: i32, w: i32, h: i32, buf: &[u32], last: &mut Option<(u64, i32, i32)>) {
    let hash = frame_hash(buf);
    let pos = POINT { x, y };
    unsafe {
        match *last {
            Some((lh, lx, ly)) if lh == hash => {
                if lx != x || ly != y {
                    // Nội dung giữ nguyên: chỉ dời cửa sổ, không tải lại bitmap.
                    UpdateLayeredWindow(hwnd, null_mut(), &pos, null(), null_mut(), null(), 0, null(), 0);
                }
            }
            _ => {
                let size = SIZE { cx: w, cy: h };
                let src = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                UpdateLayeredWindow(hwnd, null_mut(), &pos, &size, dc, &src, 0, &blend, ULW_ALPHA);
            }
        }
    }
    *last = Some((hash, x, y));
}

/// Cửa sổ đang dùng (foreground), 0 nếu không có.
pub fn foreground() -> isize {
    unsafe { GetForegroundWindow() as isize }
}
