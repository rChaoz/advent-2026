mod days;
mod examples;
mod framework;

pub use framework::{Context, DayError, DayInfo, DayResult, DayRun, Part, RunError, RunType};
pub use framework::{run_all, run_single};

/// Helper that resolves to `println!()`, disabled in release mode
#[macro_export]
macro_rules! debug {
    ($($e:expr),+) => {
        {
            #[cfg(debug_assertions)]
            {
                println!($($e),+)
            }
        }
    };
}

/// Helper that resolves to `println!()`, disabled in release mode or when running on full data
#[macro_export]
macro_rules! debug_example {
    ($context:expr, $($e:expr),+) => {
        {
            #[cfg(debug_assertions)]
            {
                if ($context.run_type == crate::RunType::Examples) {
                    println!($($e),+)
                }
            }
        }
    };
}
