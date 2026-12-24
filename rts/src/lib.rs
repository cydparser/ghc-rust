//! = GHC RTS

#![feature(likely_unlikely)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![warn(clippy::undocumented_unsafe_blocks)]
// TODO(rust): Remove after refactoring.
#![allow(unsafe_op_in_unsafe_fn)]

mod adjustor;
mod capability;
mod config;
mod event_log;
mod ffi;
mod hs_ffi;
mod os;
#[cfg(unix)]
mod posix;
mod prelude;
mod rts;
mod rts_api;
mod rts_flags;
mod rts_messages;
mod rts_startup;
mod rts_to_hs_iface;
mod rts_utils;
mod sm;
mod sparks;
mod stable_name;
mod stg;
mod time;
mod trace;
mod utils;
mod ws_deque;

