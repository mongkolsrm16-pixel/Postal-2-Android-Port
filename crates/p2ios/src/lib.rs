/// Called from the iOS app's `main.m`; winit owns UIApplicationMain and the UIKit lifecycle.
#[unsafe(no_mangle)]
pub extern "C" fn start_winit_app() {
    postal2::main();
}
