#[cfg(feature = "winit")]
pub mod native;

pub fn run() {
    #[cfg(feature = "winit")]
    native::run();
}
