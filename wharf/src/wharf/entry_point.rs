use crate::*;

pub fn run() {
    crate::init();

    crate::platform::run();

    crate::shutdown();
}

#[macro_export]
macro_rules! entrypoint {
    () => {
        fn main() {
            $crate::run();
        }
    };
}
