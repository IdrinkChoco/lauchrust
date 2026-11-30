mod core;

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel,
};

use crate::core::config::{
    ConfigManager,
    CONFIG_FILE,
};

use crate::core::launcher::Launcher;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {

    let config =
        ConfigManager::load(CONFIG_FILE)
            .expect("failed loading config");

    let app_names: Vec<slint::SharedString> =
        config
            .apps
            .iter()
            .map(|app| slint::SharedString::from(app.name.clone()))
            .collect();

    let ui = AppWindow::new()?;

    println!("{:?}", app_names);
    ui.set_apps(
        ModelRc::new(
            Rc::new(
                VecModel::from(app_names)
            )
        )
    );

    let apps = config.apps.clone();

    ui.on_app_clicked(move |index| {

        let idx = index as usize;

        if let Some(app) = apps.get(idx) {

            println!("Launching {}", app.name);

            if let Err(err) = Launcher::launch(app) {
                eprintln!(
                    "Launch error: {}",
                    err
                );
            }
        }
    });

    ui.run()?;

    Ok(())
} 