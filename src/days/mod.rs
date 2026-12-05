mod util;

use crate::DayInfo;

macro_rules! days {
    ($num:literal) => {
        use seq_macro::seq;

        seq!(N in 1..=$num {
            pub const DAYS: [DayInfo; $num] = [
                #(
                    DayInfo { name: day_~N::NAME, run: day_~N::run },
                )*
            ];
        });

        seq!(N in 1..=$num {
            mod day_~N;
        });
    };
}

days!(1);
