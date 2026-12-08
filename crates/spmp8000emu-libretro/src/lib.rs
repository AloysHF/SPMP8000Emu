// spmp8000emu-libretro - the libretro core front-end for SPMP8000Emu.
//
// This crate is built as a `cdylib` named `spmp8000emu`, producing
// `spmp8000emu.dll` or `libspmp8000emu.{so,dylib}`. Release packaging renames
// it to the `spmp8000emu_libretro` filename expected by RetroArch.
// All emulation logic lives in the shared `spmp8000emu-core` crate;
// this crate only implements the libretro C API.

#[cfg(feature = "libnx")]
mod newlib;
// Used by newlib.rs, and tested on the host
#[cfg_attr(not(feature = "libnx"), allow(dead_code))]
mod switch_dirent;
#[cfg(all(
    feature = "libnx",
    not(all(target_arch = "aarch64", target_os = "linux"))
))]
compile_error!("the libnx feature is only for the Switch build (aarch64-unknown-linux-gnu, see .gitlab-ci.yml)");

pub mod libretro;
