use std::{path::Path, thread};

use crate::config::{Config, GAME_EXE};

#[derive(Clone, Debug)]
pub struct RuntimeStatus {
    pub name: &'static str,
    pub present: bool,
}

#[derive(Clone, Debug)]
pub struct HardwareInfo {
    pub gpu_name: String,
    pub vram_mib: u64,
    pub ram_total_mib: u64,
    pub ram_avail_mib: u64,
    pub logical_cores: usize,
    pub display: Option<(u32, u32)>,
    pub core_ok: bool,
    pub game_ok: bool,
    pub shaders_ok: bool,
    pub vise_ok: bool,
    pub runtimes: Vec<RuntimeStatus>,
}

impl HardwareInfo {
    pub fn probe(config: &Config, base: &Path) -> Self {
        let (gpu_name, vram_mib) = probe_gpu();
        let (ram_total_mib, ram_avail_mib) = probe_ram();
        let logical_cores = thread::available_parallelism().map_or(0, |n| n.get());
        let display = probe_display();

        let root = config.runtime_root(base);
        let core_ok = config.paths.larp_exe.is_file();
        let game_ok = !config.paths.game_dir.as_os_str().is_empty()
            && config.paths.game_dir.join(GAME_EXE).is_file();
        let shaders_dir = if !config.paths.shader_replace.as_os_str().is_empty() {
            config.paths.shader_replace.clone()
        } else {
            root.join("shader-replace")
        };
        let shaders_ok = shaders_dir.is_dir();
        let vise_ok = root.join("vise_core.dll").is_file() && root.join("ViceHook.dll").is_file();

        let runtimes = [
            ("D3D12", root.join("D3D12").is_dir()),
            ("DLSS", root.join("dlss").is_dir()),
            ("FSR", root.join("fsr").is_dir()),
            ("XeSS", root.join("xess").is_dir()),
            ("Streamline", root.join("streamline").is_dir()),
            ("MFG", root.join("mfg").is_dir()),
        ]
        .into_iter()
        .map(|(name, present)| RuntimeStatus { name, present })
        .collect();

        Self {
            gpu_name,
            vram_mib,
            ram_total_mib,
            ram_avail_mib,
            logical_cores,
            display,
            core_ok,
            game_ok,
            shaders_ok,
            vise_ok,
            runtimes,
        }
    }
}

#[cfg(windows)]
fn probe_gpu() -> (String, u64) {
    use windows::{
        Win32::Graphics::Dxgi::{
            CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
            IDXGIAdapter1, IDXGIFactory1, IDXGIFactory6,
        },
        core::Interface,
    };

    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else {
            return ("Unknown GPU".to_owned(), 0);
        };
        let preferred = factory.cast::<IDXGIFactory6>().ok();
        for index in 0..8 {
            let adapter = match &preferred {
                Some(f) => f.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                    index,
                    DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                ),
                None => factory.EnumAdapters1(index),
            };
            let Ok(device) = adapter else { break };
            let Ok(desc) = device.GetDesc1() else { continue };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let name = String::from_utf16_lossy(&desc.Description)
                .trim_end_matches('\0')
                .to_owned();
            let vram_mib = (desc.DedicatedVideoMemory as u64) >> 20;
            return (name, vram_mib);
        }
    }
    ("Unknown GPU".to_owned(), 0)
}

#[cfg(not(windows))]
fn probe_gpu() -> (String, u64) {
    ("Unknown GPU".to_owned(), 0)
}

#[cfg(windows)]
fn probe_ram() -> (u64, u64) {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok.is_ok() {
        (status.ullTotalPhys >> 20, status.ullAvailPhys >> 20)
    } else {
        (0, 0)
    }
}

#[cfg(not(windows))]
fn probe_ram() -> (u64, u64) {
    (0, 0)
}

#[cfg(windows)]
fn probe_display() -> Option<(u32, u32)> {
    use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};

    let mut mode = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    let ok = unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut mode) };
    (ok.as_bool() && mode.dmPelsWidth > 0 && mode.dmPelsHeight > 0)
        .then_some((mode.dmPelsWidth, mode.dmPelsHeight))
}

#[cfg(not(windows))]
fn probe_display() -> Option<(u32, u32)> {
    None
}
