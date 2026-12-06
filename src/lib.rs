mod physics_experiment;
mod prototype;

#[cfg(all(feature = "physics-avian", feature = "physics-rapier"))]
compile_error!("Select only one physics backend: physics-avian or physics-rapier.");

pub fn run() {
    let crashview_config = crashview::Config::new("TEUS Lab", env!("CARGO_PKG_VERSION"));
    if let Some(report) = crashview::init(crashview_config) {
        crashview::viewer::run(report);
        return;
    }

    prototype::run();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(android_app: bevy::android::android_activity::AndroidApp) {
    let _ = bevy::android::ANDROID_APP.set(android_app);
    run();
}
