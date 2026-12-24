//! Preguntas al sistema para no molestar: pantalla completa e inactividad.
#[cfg(windows)]
mod sistema {
    use windows_sys::Win32::{
        Foundation::RECT,
        Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
        System::SystemInformation::GetTickCount,
        UI::{
            Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            Shell::{SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN},
            WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowRect},
        },
    };

    /// Hay un juego, video o presentación a pantalla completa. También mira el
    /// tamaño de la ventana, porque los juegos «sin bordes» no avisan a Windows.
    pub fn ocupada() -> bool {
        unsafe {
            let mut s = 0;
            if SHQueryUserNotificationState(&mut s) == 0 && matches!(s, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE) {
                return true;
            }
            let v = GetForegroundWindow();
            if v.is_null() {
                return false;
            }
            let mut clase = [0u16; 64];
            let n = GetClassNameW(v, clase.as_mut_ptr(), 64).max(0) as usize;
            // El escritorio también ocupa toda la pantalla
            if matches!(String::from_utf16_lossy(&clase[..n]).as_str(), "Progman" | "WorkerW") {
                return false;
            }
            let mut r: RECT = std::mem::zeroed();
            let mut m: MONITORINFO = std::mem::zeroed();
            m.cbSize = size_of::<MONITORINFO>() as u32;
            if GetWindowRect(v, &mut r) == 0 || GetMonitorInfoW(MonitorFromWindow(v, MONITOR_DEFAULTTONEAREST), &mut m) == 0 {
                return false;
            }
            let t = m.rcMonitor;
            r.left == t.left && r.top == t.top && r.right == t.right && r.bottom == t.bottom
        }
    }

    pub fn segundos_inactivo() -> u64 {
        unsafe {
            let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
            if GetLastInputInfo(&mut i) == 0 {
                return 0;
            }
            GetTickCount().wrapping_sub(i.dwTime) as u64 / 1000
        }
    }
}

/// En Linux se pregunta a X11. En Wayland no hay forma común de saberlo: solo
/// se detectan los juegos que corren sobre XWayland y, si falla, no se espera.
#[cfg(not(windows))]
mod sistema {
    use x11rb::protocol::{screensaver::ConnectionExt as _, xproto::{AtomEnum, ConnectionExt as _}};

    fn completa() -> Option<bool> {
        let (c, p) = x11rb::connect(None).ok()?;
        let raiz = x11rb::connection::Connection::setup(&c).roots.get(p)?.root;
        let atomo = |n: &[u8]| Some(c.intern_atom(false, n).ok()?.reply().ok()?.atom);
        let activa = c.get_property(false, raiz, atomo(b"_NET_ACTIVE_WINDOW")?, AtomEnum::WINDOW, 0, 1).ok()?.reply().ok()?.value32()?.next()?;
        if activa == 0 {
            return Some(false);
        }
        let buscado = atomo(b"_NET_WM_STATE_FULLSCREEN")?;
        let r = c.get_property(false, activa, atomo(b"_NET_WM_STATE")?, AtomEnum::ATOM, 0, 32).ok()?.reply().ok()?;
        let hay = r.value32()?.any(|a| a == buscado);
        Some(hay)
    }

    fn inactivo() -> Option<u64> {
        // Con Wayland el contador de X11 no ve toda la actividad
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return None;
        }
        let (c, p) = x11rb::connect(None).ok()?;
        let raiz = x11rb::connection::Connection::setup(&c).roots.get(p)?.root;
        let r = c.screensaver_query_info(raiz).ok()?.reply().ok()?;
        Some(r.ms_since_user_input as u64 / 1000)
    }

    pub fn ocupada() -> bool {
        completa().unwrap_or(false)
    }
    pub fn segundos_inactivo() -> u64 {
        inactivo().unwrap_or(0)
    }
}

pub use sistema::*;
