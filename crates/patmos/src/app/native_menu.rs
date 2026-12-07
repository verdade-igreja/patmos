//! The menus in the system menu bar (macOS).
//!
//! The entries come from [`view::menu_defs`], the same list the in-window bar draws, and a press
//! sends the same [`view::Intent`] the bar would. Other systems get a stub: their menus are
//! drawn in the window.

pub(crate) use imp::NativeMenu;

#[cfg(target_os = "macos")]
mod imp {
    use std::sync::Arc;
    use std::sync::mpsc::{self, Receiver};

    use eframe::egui;
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

    use crate::app::view::{self, Intent, Tick};
    use crate::i18n::Tr;

    const ID_PREFIX: &str = "patmos-menu-";

    /// The shortcut shown beside a menu row. Only F7 is one today.
    fn menu_accelerator(key: Option<&str>) -> Option<Accelerator> {
        match key {
            Some("F7") => Some(Accelerator::new(Modifiers::empty(), Code::F7)),
            _ => None,
        }
    }

    pub(crate) struct NativeMenu {
        /// Kept alive: dropping the menu removes it from the menu bar.
        _menu: Menu,
        ticks: Vec<(CheckMenuItem, Tick, bool)>,
        pressed: Receiver<Intent>,
    }

    impl NativeMenu {
        /// Builds the menu bar and installs it for the application. Call on the main thread
        /// after the window exists. A press wakes `ctx` so the next frame acts on it.
        pub(crate) fn install(tr: &Tr, ctx: &egui::Context) -> Option<Self> {
            let menu = Menu::new();
            let app = Submenu::new("Patmos", true);
            app.append_items(&[
                &PredefinedMenuItem::about(None, None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::services(None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::hide(None),
                &PredefinedMenuItem::hide_others(None),
                &PredefinedMenuItem::show_all(None),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::quit(None),
            ])
            .ok()?;
            menu.append(&app).ok()?;

            let mut intents = Vec::new();
            let mut ticks = Vec::new();
            for def in view::menu_defs() {
                let submenu = Submenu::new(tr.t(def.title_id), true);
                for item in def.items {
                    let id = format!("{ID_PREFIX}{}", intents.len());
                    intents.push(item.intent);
                    let label = tr.t(item.label_id);
                    let accelerator = menu_accelerator(item.key);
                    match item.tick {
                        Some(tick) => {
                            let check = CheckMenuItem::with_id(id, label, true, false, accelerator);
                            submenu.append(&check).ok()?;
                            ticks.push((check, tick, false));
                        }
                        None => submenu
                            .append(&MenuItem::with_id(id, label, true, accelerator))
                            .ok()?,
                    }
                }
                menu.append(&submenu).ok()?;
            }

            let intents = Arc::new(intents);
            let (sender, pressed) = mpsc::channel();
            let wake = ctx.clone();
            MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
                let index = event
                    .id
                    .as_ref()
                    .strip_prefix(ID_PREFIX)
                    .and_then(|index| index.parse::<usize>().ok());
                if let Some(intent) = index.and_then(|index| intents.get(index)) {
                    let _ = sender.send(*intent);
                    wake.request_repaint();
                }
            })));
            menu.init_for_nsapp();
            Some(Self {
                _menu: menu,
                ticks,
                pressed,
            })
        }

        /// Puts the ticks (Ver, "Celular") in step with the app. Only a change touches the menu.
        pub(crate) fn sync(&mut self, state: &[(Tick, bool)]) {
            for (item, tick, shown) in &mut self.ticks {
                let on = state.iter().any(|(candidate, on)| candidate == tick && *on);
                if on != *shown {
                    item.set_checked(on);
                    *shown = on;
                }
            }
        }

        /// What was chosen since the last frame.
        pub(crate) fn pressed(&self) -> Vec<Intent> {
            self.pressed.try_iter().collect()
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use eframe::egui;

    use crate::app::view::{Intent, Tick};
    use crate::i18n::Tr;

    pub(crate) struct NativeMenu;

    impl NativeMenu {
        pub(crate) fn install(_tr: &Tr, _ctx: &egui::Context) -> Option<Self> {
            None
        }

        pub(crate) fn sync(&mut self, _state: &[(Tick, bool)]) {}

        pub(crate) fn pressed(&self) -> Vec<Intent> {
            Vec::new()
        }
    }
}
