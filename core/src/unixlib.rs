use core::ffi::c_void;

use crate::win::*;

#[allow(non_camel_case_types)]
pub type unixlib_handle_t = u64;
#[allow(non_camel_case_types)]
pub type unixlib_module_t = u64;

#[allow(non_camel_case_types)]
pub type unixlib_entry_t = unsafe extern "C-unwind" fn(args: *mut c_void) -> NTSTATUS;

crate::win_c! {unsafe {
	pub fn __wine_load_unix_lib(
		name: *const UNICODE_STRING,
		lib: *mut unixlib_module_t, handle: *mut unixlib_handle_t,
	) -> NTSTATUS;
	pub fn __wine_unload_unix_lib(lib: *mut unixlib_module_t) -> NTSTATUS;
}}
