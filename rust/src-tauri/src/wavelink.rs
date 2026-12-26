//! Fix Wave Link's output binding for Bluetooth headsets on Windows.
//!
//! Windows exposes a Bluetooth headset as two Core Audio render endpoints: the
//! A2DP one ("<name> Stereo", full quality) and the Hands-Free HFP one
//! ("<name> Hands-Free AG Audio", 8/16 kHz mono). Elgato Wave Link 3.5 stores
//! every mix's physical output as a render endpoint GUID in
//! `%LOCALAPPDATA%\Packages\Elgato.WaveLink_*\LocalState\Settings.json`, and it
//! can save the HFP endpoint under the A2DP display name. The mix then plays
//! through the 16 kHz endpoint, and the moment the user disables
//! "Hands-Free AG Audio" in Windows sound settings the pipeline dies
//! (`AUDCLNT_E_DEVICE_INVALIDATED`) and the mix stays silent on every reconnect
//! until the entry is pointed back at the A2DP endpoint.
//!
//! This module detects that misbinding, rewrites the endpoint GUID in the saved
//! settings to the A2DP endpoint, and restarts Wave Link so it reloads them.

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::mem::size_of;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use windows::core::{PWSTR, BOOL};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_TERMINATE,
};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const WL_EXE: &str = "Elgato.WaveLink.exe";
const RENDER_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render";
const PKEY_JACK: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},6";
const PKEY_PNP: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},2";
const PKEY_DESC: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},2";
const RENDER_PREFIX: &str = "{0.0.0.00000000}.";

#[derive(Clone, Debug)]
pub struct Endpoint {
    /// Registry subkey name, e.g. `{9e92d983-5c17-45af-aeee-4cb507306f0d}`.
    pub key: String,
    /// Base state from `DeviceState` (1 active, 2 disabled, 4 not present, 8 unplugged).
    pub state: u32,
    /// PnP id, e.g. `{1}.BTHENUM\{0000110B-...}\8&F5D9499&0&045A3D00D9DA_C00000000`.
    pub pnp: String,
    /// Interface name, e.g. `CMF Buds Neo Stereo`.
    pub iface: String,
    /// Device description, e.g. `耳机`.
    pub desc: String,
}

impl Endpoint {
    fn is_hfp(&self) -> bool {
        self.pnp.to_ascii_uppercase().contains("BTHHFENUM") || self.iface.contains("Hands-Free AG Audio")
    }
    fn is_a2dp(&self) -> bool {
        self.pnp.to_ascii_uppercase().contains(r"BTHENUM\{0000110B")
    }
    fn present(&self) -> bool {
        matches!(self.state & 0xF, 1 | 8)
    }
    fn friendly(&self) -> String {
        format!("{} ({})", self.desc, self.iface)
    }
    /// PnP instance part, e.g. `8&f5d9499&0&045a3d00d9da_c00000000`.
    fn instance(&self) -> String {
        self.pnp.rsplit('\\').next().unwrap_or("").to_ascii_lowercase()
    }
}

/// All render endpoints known to Windows, read from the MMDevices registry key.
pub fn render_endpoints() -> Vec<Endpoint> {
    let mut out = Vec::new();
    let Ok(render) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(RENDER_KEY, KEY_READ) else {
        return out;
    };
    for key in render.enum_keys().flatten() {
        let Ok(ep) = render.open_subkey_with_flags(&key, KEY_READ) else { continue };
        let state = ep.get_value::<u32, _>("DeviceState").unwrap_or(0);
        let Ok(props) = ep.open_subkey_with_flags("Properties", KEY_READ) else { continue };
        let sz = |name: &str| props.get_value::<String, _>(name).unwrap_or_default();
        out.push(Endpoint {
            key: key.clone(),
            state,
            pnp: sz(PKEY_PNP),
            iface: sz(PKEY_JACK),
            desc: sz(PKEY_DESC),
        });
    }
    out
}

/// Wave Link's live settings file, if Wave Link is installed on this machine.
pub fn settings_path() -> Option<PathBuf> {
    let local = std::env::var("LOCALAPPDATA").ok()?;
    let packages = PathBuf::from(local).join("Packages");
    for entry in fs::read_dir(&packages).ok()?.flatten() {
        let name = entry.file_name();
        if name.to_string_lossy().starts_with("Elgato.WaveLink_") {
            let p = entry.path().join("LocalState").join("Settings.json");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn read_shared(path: &Path) -> Option<Vec<u8>> {
    // Wave Link keeps Settings.json open for writing, so share read+write+delete.
    for _ in 0..20 {
        if let Ok(mut f) = OpenOptions::new().read(true).share_mode(7).open(path) {
            let mut buf = Vec::new();
            if f.read_to_end(&mut buf).is_ok() {
                return Some(buf);
            }
        }
        sleep(Duration::from_millis(100));
    }
    None
}

fn endpoint_for<'a>(eps: &'a [Endpoint], id: &str) -> Option<&'a Endpoint> {
    let trimmed = id.trim();
    let name = trimmed.strip_prefix(RENDER_PREFIX).unwrap_or(trimmed);
    eps.iter().find(|e| e.key.eq_ignore_ascii_case(name))
}

/// True when some mix output is bound to an HFP render endpoint.
fn has_hfp_binding(eps: &[Endpoint], doc: &Value) -> bool {
    doc["MixerConfiguration"]["MixSettings"]
        .as_object()
        .is_some_and(|mixes| {
            mixes.values().any(|mix| {
                mix["OutputDevices"].as_array().is_some_and(|outs| {
                    outs.iter().any(|od| od["Id"].as_str().and_then(|id| endpoint_for(eps, id)).is_some_and(|e| e.is_hfp()))
                })
            })
        })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fix {
    pub mix: String,
    pub from: String,
    pub to: String,
    pub label: String,
}

/// Point a mix output that is bound to an HFP endpoint back at the A2DP endpoint
/// of the same headset. Returns what was changed; `doc` is edited in place.
pub fn plan_fixes(eps: &[Endpoint], doc: &mut Value) -> Vec<Fix> {
    let mut fixes = Vec::new();
    let Some(mixes) = doc["MixerConfiguration"]["MixSettings"].as_object_mut() else { return fixes };
    for (mix_id, mix) in mixes.iter_mut() {
        let mix_name = mix["Name"].as_str().filter(|s| !s.is_empty()).unwrap_or(mix_id).to_string();
        let Some(outs) = mix["OutputDevices"].as_array_mut() else { continue };
        for od in outs.iter_mut() {
            let Some(id) = od["Id"].as_str().map(str::to_string) else { continue };
            let Some(ep) = endpoint_for(eps, &id) else { continue };
            if !ep.is_hfp() {
                continue;
            }
            let friendly = od["FriendlyName"].as_str().unwrap_or("").to_string();
            let wave = od["WaveLinkDeviceId"].as_str().unwrap_or("").to_ascii_lowercase();
            let a2dp: Vec<&Endpoint> = eps.iter().filter(|e| e.is_a2dp() && e.present()).collect();
            // Prefer the A2DP endpoint the entry was meant for: same display name,
            // or the same PnP instance as the stored Wave Link device path.
            let pick = a2dp
                .iter()
                .find(|e| !friendly.is_empty() && e.friendly() == friendly)
                .or_else(|| a2dp.iter().find(|e| !wave.is_empty() && wave.contains(&e.instance())))
                .or_else(|| if a2dp.len() == 1 { Some(&a2dp[0]) } else { None })
                .copied();
            let Some(a2dp) = pick else { continue };
            let new_id = if id.trim().starts_with(RENDER_PREFIX) {
                format!("{RENDER_PREFIX}{}", a2dp.key)
            } else {
                a2dp.key.clone()
            };
            od["Id"] = Value::String(new_id.clone());
            fixes.push(Fix { mix: mix_name.clone(), from: id, to: new_id, label: friendly });
        }
    }
    fixes
}

fn wl_processes() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else { return out };
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut ok = unsafe { Process32FirstW(snap, &mut entry) }.is_ok();
    while ok {
        let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
        let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
        if name.eq_ignore_ascii_case(WL_EXE) {
            let mut path = String::new();
            if let Ok(h) = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, entry.th32ProcessID) } {
                let mut buf = [0u16; 1024];
                let mut n = buf.len() as u32;
                if unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_FORMAT(0), PWSTR(buf.as_mut_ptr()), &mut n) }.is_ok() {
                    path = String::from_utf16_lossy(&buf[..n as usize]);
                }
                unsafe {
                    let _ = CloseHandle(h);
                }
            }
            out.push((entry.th32ProcessID, path));
        }
        ok = unsafe { Process32NextW(snap, &mut entry) }.is_ok();
    }
    unsafe {
        let _ = CloseHandle(snap);
    }
    out
}

unsafe extern "system" fn close_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let pid = *(lparam.0 as *const u32);
    let mut wpid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut wpid));
    if wpid == pid {
        let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        return BOOL(0);
    }
    BOOL(1)
}

fn is_running(pid: u32) -> bool {
    wl_processes().iter().any(|(p, _)| *p == pid)
}

/// Ask Wave Link to close, then terminate it if it is still around. Returns the
/// executable path of the instance that was running (empty if none).
fn stop_wave_link() -> String {
    let procs = wl_processes();
    let exe = procs.iter().find(|(_, e)| !e.is_empty()).map(|(_, e)| e.clone()).unwrap_or_default();
    if procs.is_empty() {
        return exe;
    }
    for (pid, _) in &procs {
        let _ = unsafe { EnumWindows(Some(close_window), LPARAM(pid as *const u32 as isize)) };
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline && procs.iter().any(|(p, _)| is_running(*p)) {
        sleep(Duration::from_millis(200));
    }
    for (pid, _) in &procs {
        if is_running(*pid) {
            if let Ok(h) = unsafe { OpenProcess(PROCESS_TERMINATE, false, *pid) } {
                unsafe {
                    let _ = TerminateProcess(h, 0);
                    let _ = CloseHandle(h);
                }
            }
        }
    }
    sleep(Duration::from_millis(800));
    exe
}

fn start_wave_link(exe: &str) {
    // Wave Link is an MSIX package; launch it through its AppUserModelId when possible
    // (`...\Packages\<PackageFamilyName>\LocalState\Settings.json`).
    let aumid = settings_path().and_then(|p| {
        let pkg = p.parent()?.parent()?;
        pkg.file_name().map(|n| format!("shell:AppsFolder\\{}!App", n.to_string_lossy()))
    });
    if let Some(a) = aumid.as_deref() {
        let _ = std::process::Command::new("explorer.exe").arg(a).spawn();
    }
    let deadline = Instant::now() + Duration::from_secs(6);
    while Instant::now() < deadline && wl_processes().is_empty() {
        sleep(Duration::from_millis(300));
    }
    if wl_processes().is_empty() && !exe.is_empty() {
        let _ = std::process::Command::new(exe).spawn();
    }
}

fn unix_time() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Log a line to `%APPDATA%\local.nothingwindowsui.app\audio-repair.log`.
pub fn log(msg: &str) {
    let Ok(appdata) = std::env::var("APPDATA") else { return };
    let dir = PathBuf::from(appdata).join("local.nothingwindowsui.app");
    let _ = fs::create_dir_all(&dir);
    let line = format!("[{}] {}\n", unix_time(), msg);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(dir.join("audio-repair.log")) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// Detect and repair a misbound Wave Link output. Returns a description of what
/// was fixed, or None when there is nothing to do.
pub fn repair_if_needed() -> Option<String> {
    let path = settings_path()?;
    // The A2DP endpoint can appear a moment after the RFCOMM link: retry briefly.
    let mut doc: Option<Value> = None;
    let mut fixes = Vec::new();
    for attempt in 0..10 {
        let eps = render_endpoints();
        let raw = read_shared(&path)?;
        let text = String::from_utf8_lossy(&raw);
        let mut parsed: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        let found = plan_fixes(&eps, &mut parsed);
        if !found.is_empty() {
            doc = Some(parsed);
            fixes = found;
            break;
        }
        let a2dp_present = eps.iter().any(|e| e.is_a2dp() && e.present());
        if !has_hfp_binding(&eps, &parsed) || a2dp_present {
            return None;
        }
        if attempt == 4 {
            return None;
        }
        sleep(Duration::from_secs(1));
    }
    let doc = doc?;
    if fixes.is_empty() {
        return None;
    }
    let backup = path.with_extension("json.nothing-ui.bak");
    if !backup.exists() {
        if let Some(raw) = read_shared(&path) {
            let _ = fs::write(&backup, raw);
        }
    }
    // Stop Wave Link first so it cannot overwrite the patched file on exit.
    let was_running = !wl_processes().is_empty();
    let exe = stop_wave_link();
    let out = serde_json::to_vec(&doc).ok()?;
    fs::write(&path, out).ok()?;
    if was_running {
        start_wave_link(&exe);
    }
    let mut desc = Vec::new();
    for f in &fixes {
        desc.push(format!("mix '{}' output '{}': {} -> {}", f.mix, f.label, f.from, f.to));
    }
    Some(desc.join("; "))
}
