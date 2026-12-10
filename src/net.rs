// Kiểm tra có kết nối Internet không (Network List Manager của Windows, không gửi gì ra mạng).

use windows::Win32::Networking::NetworkListManager::{INetworkListManager, NetworkListManager};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

pub struct Net {
    nlm: Option<INetworkListManager>,
}

impl Net {
    /// Gọi sau khi COM đã khởi tạo (audio::Meter::new làm việc đó).
    pub fn new() -> Self {
        let nlm = unsafe { CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL).ok() };
        Net { nlm }
    }

    /// Some(true/false) nếu biết, None nếu không hỏi được Windows.
    pub fn online(&self) -> Option<bool> {
        let nlm = self.nlm.as_ref()?;
        unsafe { nlm.IsConnectedToInternet().ok().map(|b| b.as_bool()) }
    }
}
