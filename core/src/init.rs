/// Exports some code to be run
/// when this shared library is loaded as a Windows DLL or EXE.
/// 
/// The body of the function is specified by the macro contents,
/// and it is only run once,
/// from `__wine_spec_dll_entry` or `__wine_spec_exe_entry`
/// implemented in `winecrt0`.
/// 
/// # Examples
/// ```
/// # use winelib_core::on_init;
/// on_init! {
///     println!("Hello, Wine!");
/// }
/// ```
#[macro_export]
macro_rules! on_init {
	{$($t:tt)*} => {
		const _: () = {
			#[unsafe(no_mangle)]
			extern "C" fn __wine_init_so_dll() {
				$($t)*
			}
		};
	};
}
