//! Bouton du programme dans la barre des tâches : progression des réceptions en cours, sous
//! Windows. Rien sous les autres systèmes, qui n'ont pas d'équivalent commun.

#[cfg(windows)]
pub use imp::Taskbar;

#[cfg(not(windows))]
#[derive(Default)]
pub struct Taskbar;

#[cfg(not(windows))]
impl Taskbar {
    pub fn set(&mut self, _frame: &eframe::Frame, _progress: Option<f32>) {}
}

#[cfg(windows)]
mod imp {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Shell::{ITaskbarList3, TBPF_NOPROGRESS, TBPF_NORMAL, TaskbarList};

    /// Graduations de la barre.
    const STEPS: u64 = 1000;

    #[derive(Default)]
    pub struct Taskbar {
        /// Créée au premier affichage d'une progression.
        list: Option<ITaskbarList3>,
        /// Dernière valeur donnée à Windows (en graduations), pour ne l'appeler qu'aux changements.
        shown: Option<u64>,
    }

    impl Taskbar {
        /// Progression de 0 à 1, ou aucune (barre retirée).
        pub fn set(&mut self, frame: &eframe::Frame, progress: Option<f32>) {
            let value = progress.map(|p| (p.clamp(0.0, 1.0) * STEPS as f32) as u64);
            if value == self.shown {
                return;
            }
            self.shown = value;
            let Ok(handle) = frame.window_handle() else { return };
            let RawWindowHandle::Win32(handle) = handle.as_raw() else {
                return;
            };
            let hwnd = HWND(handle.hwnd.get() as *mut _);
            // SAFETY : appels COM sur le thread de l'interface, fenêtre du programme valide.
            unsafe {
                if self.list.is_none() {
                    // Déjà fait en général par la bibliothèque des fenêtres : sans effet alors.
                    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                    self.list = CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER)
                        .ok()
                        .filter(|list| list.HrInit().is_ok());
                }
                let Some(list) = &self.list else { return };
                match value {
                    Some(value) => {
                        let _ = list.SetProgressState(hwnd, TBPF_NORMAL);
                        let _ = list.SetProgressValue(hwnd, value, STEPS);
                    }
                    None => {
                        let _ = list.SetProgressState(hwnd, TBPF_NOPROGRESS);
                    }
                }
            }
        }
    }
}
