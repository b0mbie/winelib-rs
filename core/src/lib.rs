#![no_std]

pub mod win;

pub mod unixlib;

mod init;

#[doc(hidden)]
#[macro_export]
macro_rules! __with_abi {
	{
		$abi:literal
		$(#[$attr:meta])*
		unsafe $($t:tt)*
	} => {
		$(#[$attr])*
		unsafe extern $abi $($t)*
	};
	{
		$abi:literal
		$(#[$attr:meta])+
		$($t:tt)*
	} => {
		$(#[$attr])+
		extern $abi $($t)*
	};
	{
		$abi:literal
		$($t:tt)*
	} => {
		extern $abi $($t)*
	};
}

#[cfg(target_arch = "x86")]
#[macro_export]
macro_rules! win_c {
	{$($t:tt)*} => {
		$crate::__with_abi! {
			"cdecl"
			$($t)*
		}
	};
}

#[cfg(target_arch = "x86_64")]
#[macro_export]
macro_rules! win_c {
	{$($t:tt)*} => {
		$crate::__with_abi! {
			"win64"
			$($t)*
		}
	};
}
