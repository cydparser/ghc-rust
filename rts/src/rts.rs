use crate::prelude::*;

#[cfg(test)]
mod tests;

#[ffi(compiler)]
#[cfg(not(feature = "in_stg_code"))]
pub const IN_STG_CODE: u32 = 0;

macro_rules! RTS_UNLIKELY {
    ($expr:expr) => {
        ::std::hint::unlikely($expr)
    };
}

pub(crate) use RTS_UNLIKELY;

macro_rules! RTS_LIKELY {
    ($expr:expr) => {
        ::std::hint::likely($expr)
    };
}

pub(crate) use RTS_LIKELY;
