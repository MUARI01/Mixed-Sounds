#![windows_subsystem = "windows"]

mod audio;
mod localization;
mod system;
mod ui;
mod win_audio;

use eframe::egui;
use ui::{MixedSoundsApp, INITIAL_WINDOW_SIZE, MIN_WINDOW_SIZE};

fn window_icon_data() -> egui::IconData {
    let icon = image::load_from_memory_with_format(
        include_bytes!("../mixedsounds.ico"),
        image::ImageFormat::Ico,
    )
    .expect("failed to decode bundled window icon")
    .into_rgba8();

    egui::IconData {
        width: icon.width(),
        height: icon.height(),
        rgba: icon.into_raw(),
    }
}

fn main() -> eframe::Result<()> {
    let _instance_guard = match system::SingleInstanceGuard::acquire() {
        Ok(Some(guard)) => guard,
        Ok(None) => {
            if !system::activate_existing_instance() {
                system::show_startup_error(
                    "Mixed Sounds is already running, but its window could not be activated.",
                );
            }
            return Ok(());
        }
        Err(error) => {
            system::show_startup_error(&format!(
                "Could not check whether Mixed Sounds is already running: {error}"
            ));
            return Err(eframe::Error::AppCreation(Box::new(error)));
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(INITIAL_WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE)
            .with_icon(window_icon_data()),
        ..Default::default()
    };

    eframe::run_native(
        "Mixed Sounds",
        options,
        Box::new(|cc| Ok(Box::new(MixedSoundsApp::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_window_icon_decodes_to_rgba() {
        let icon = window_icon_data();
        assert_eq!(icon.width, 256);
        assert_eq!(icon.height, 256);
        assert_eq!(icon.rgba.len(), (icon.width * icon.height * 4) as usize);
    }
}
