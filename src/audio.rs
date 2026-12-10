// Đo âm lượng đang phát ra loa (Core Audio peak meter) để biết khi nào có nhạc.

use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};

pub struct Meter {
    meter: Option<IAudioMeterInformation>,
    calls: u32,
}

impl Meter {
    pub fn new() -> Self {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        Meter {
            meter: Self::open(),
            calls: 0,
        }
    }

    fn open() -> Option<IAudioMeterInformation> {
        unsafe {
            let e: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let dev = e.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
            dev.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None).ok()
        }
    }

    /// Mức âm thanh đỉnh hiện tại (0..1).
    pub fn peak(&mut self) -> f32 {
        self.calls += 1;
        // Mở lại định kỳ để theo kịp khi đổi loa/tai nghe mặc định.
        if self.calls.is_multiple_of(300) {
            self.meter = Self::open();
        }
        match &self.meter {
            Some(m) => unsafe { m.GetPeakValue().unwrap_or(0.0) },
            None => 0.0,
        }
    }
}
