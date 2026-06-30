use rustc_hash::FxHashSet;
use std::{
	fmt,
	hash::{
		Hash, Hasher,
	},
};

use crate::{Str, Array};

pub enum Decl {
	Variable {
		flags: Flags,
		data: Option<Str>,
	},
	Extern {
		flags: Flags,
		symbol_name: Option<Str>,
	},
	Stub {
		flags: Flags,
		args: Option<Array<Arg>>,
	},
	Equate {
		flags: Flags,
		data: Str,
	},
	Function {
		ty: FuncType,
		flags: Flags,
		args: Array<Arg>,
		handler: Option<Str>,
	},
}

impl Decl {
	pub fn hash<H: Hasher>(&self, state: &mut H) {
		match self {
			Self::Variable { flags, data } => {
				hash_set(flags, state);
				data.hash(state);
			}
			Self::Extern { flags, symbol_name } => {
				hash_set(flags, state);
				symbol_name.hash(state);
			}
			Self::Stub { flags, args } => {
				hash_set(flags, state);
				args.hash(state);
			}
			Self::Equate { flags, data } => {
				hash_set(flags, state);
				data.hash(state);
			}
			Self::Function { ty, flags, args, handler } => {
				ty.hash(state);
				hash_set(flags, state);
				args.hash(state);
				handler.hash(state);
			}
		}
	}

	pub fn display(&self, export_name: &str) -> impl fmt::Display {
		FmtFn(move |f| {
			match self {
				Self::Variable { flags, data } => {
					let flags = fmt_flags(flags);
					write!(f, "variable {flags} {export_name}(")?;
					if let Some(data) = data {
						f.write_str(data)?;
					}
					f.write_str(")")
				}
				Self::Extern { flags, symbol_name } => {
					let flags = fmt_flags(flags);
					write!(f, "extern {flags} {export_name}")?;
					if let Some(symbol_name) = symbol_name {
						f.write_str(" ")?;
						f.write_str(symbol_name)?;
					}
					Ok(())
				}
				Self::Stub { flags, args } => {
					let flags = fmt_flags(flags);
					write!(f, "stub {flags} {export_name}")?;
					if let Some(args) = args {
						let args = fmt_spaced(args);
						write!(f, "({args})")?;
					}
					Ok(())
				}
				Self::Equate { flags, data } => {
					let flags = fmt_flags(flags);
					write!(f, "equate {flags} {export_name} {data}")
				}
				Self::Function { ty, flags, args, handler } => {
					let flags = fmt_flags(flags);
					let args = fmt_spaced(args);
					write!(f, "{ty} {flags} {export_name} ({args})")?;
					if let Some(handler) = handler {
						f.write_str(" ")?;
						f.write_str(handler)?;
					}
					Ok(())
				}
			}
		})
	}
}

pub type Flags = rustc_hash::FxHashSet<Flag>;

fn hash_set<T: Hash, H: Hasher>(set: &FxHashSet<T>, state: &mut H) {
	for elem in set {
		elem.hash(state);
	}
}

struct FmtFn<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result>(pub F);
impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> fmt::Display for FmtFn<F> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.0(f)
	}
}

fn fmt_spaced<T: fmt::Display>(array: &[T]) -> impl fmt::Display {
	FmtFn(move |f| {
		let mut iter = array.iter();
		if let Some(first) = iter.next() {
			first.fmt(f)?;
			for elem in iter {
				f.write_str(" ")?;
				elem.fmt(f)?;
			}
		}
		Ok(())
	})
}

fn fmt_flags(flags: &Flags) -> impl fmt::Display {
	FmtFn(move |f| {
		let mut iter = flags.iter();
		if let Some(first) = iter.next() {
			fmt::Display::fmt(first, f)?;
			for elem in iter {
				f.write_str(" ")?;
				fmt::Display::fmt(elem, f)?;
			}
		}
		Ok(())
	})
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Flag {
	NoRelay,
	NoName,
	Ret16,
	Ret64,
	Register,
	Private,
	Ordinal,
	Arch(Str),
}

impl fmt::Display for Flag {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::NoRelay => f.write_str("-norelay"),
			Self::NoName => f.write_str("-noname"),
			Self::Ret16 => f.write_str("-ret16"),
			Self::Ret64 => f.write_str("-ret64"),
			Self::Register => f.write_str("-register"),
			Self::Private => f.write_str("-private"),
			Self::Ordinal => f.write_str("-ordinal"),
			Self::Arch(cpu) => {
				f.write_str("-arch=")?;
				f.write_str(cpu)
			}
		}
	}
}

#[derive(Hash)]
pub enum FuncType {
	Stdcall,
	Pascal,
	Cdecl,
	Varargs,
	Thiscall,
}

impl fmt::Display for FuncType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Stdcall => f.write_str("stdcall"),
			Self::Pascal => f.write_str("pascal"),
			Self::Cdecl => f.write_str("cdecl"),
			Self::Varargs => f.write_str("varargs"),
			Self::Thiscall => f.write_str("thiscall"),
		}
	}
}

#[derive(Hash)]
pub enum Arg {
	Word, SWord,
	Long,
	Int64,
	Int128,
	Float, Double,
	Ptr, SegPtr,
	Str, WStr, SegStr,
}

impl fmt::Display for Arg {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Word => f.write_str("word"),
			Self::SWord => f.write_str("s_word"),
			Self::Long => f.write_str("long"),
			Self::Int64 => f.write_str("int64"),
			Self::Int128 => f.write_str("int128"),
			Self::Float => f.write_str("float"),
			Self::Double => f.write_str("double"),
			Self::Ptr => f.write_str("ptr"),
			Self::SegPtr => f.write_str("segptr"),
			Self::Str => f.write_str("str"),
			Self::WStr => f.write_str("wstr"),
			Self::SegStr => f.write_str("segstr"),
		}
	}
}
