use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder};

pub enum TrayAction {
    ResetPosition,
    ToggleStartup,
    Quit,
}

/// Manages the Windows system tray icon and context menu.
pub struct TrayController {
    _icon: TrayIcon,
    reset_id: tray_icon::menu::MenuId,
    startup_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
}

impl TrayController {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let menu = Menu::new();
        let reset = MenuItem::new("Reset Position", true, None);
        let startup = MenuItem::new("Launch at Startup", true, None);
        let quit = MenuItem::new("Quit", true, None);

        let reset_id = reset.id().clone();
        let startup_id = startup.id().clone();
        let quit_id = quit.id().clone();

        menu.append(&reset)?;
        menu.append(&startup)?;
        menu.append(&quit)?;

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Kraw — Edge Utility Drawer")
            .build()?;

        Ok(Self {
            _icon: icon,
            reset_id,
            startup_id,
            quit_id,
        })
    }

    pub fn poll_action(&self) -> Option<TrayAction> {
        let event = MenuEvent::receiver().try_recv().ok()?;
        if event.id == self.reset_id {
            Some(TrayAction::ResetPosition)
        } else if event.id == self.startup_id {
            Some(TrayAction::ToggleStartup)
        } else if event.id == self.quit_id {
            Some(TrayAction::Quit)
        } else {
            None
        }
    }
}
