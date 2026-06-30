#![allow(non_camel_case_types, non_snake_case, unsafe_op_in_unsafe_fn, non_upper_case_globals)]
#![allow(clippy::missing_safety_doc, clippy::upper_case_acronyms)]

#[repr(C)]
pub struct UNICODE_STRING {
	pub Length: USHORT,
	pub MaximumLength: USHORT,
	pub Buffer: PWCH,
}

pub type NTSTATUS = LONG;
pub type PWCH = *mut WCHAR;
type LONG = i32;
type USHORT = u16;
type WCHAR = wchar_t;
type wchar_t = u16;
