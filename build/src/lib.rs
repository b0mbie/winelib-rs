use rustc_hash::{
	FxHashMap, FxHasher,
};
use std::{
	env::{
		VarError, var,
	},
	fmt,
	fs::File,
	hash::Hasher,
	io::{
		Write,
		Error as IoError,
		Result as IoResult,
	},
	path::PathBuf,
};

pub(crate) mod spec;

pub use spec::{
	Arg, FuncType,
	Flags, Flag,
};

pub fn try_setup(spec: Spec<'_>) -> Result<(), BuildError> {
	link_wine_rt();
	keep_wine_symbols().map_err(BuildError::Var)?;
	match spec {
		Spec::Map(map) => spec_from_map(map),
		Spec::Path(path) => {
			println!("cargo::rerun-if-changed={path}");
			spec_from_path(path);
			Ok(())
		}
	}
}

pub fn spec_from_map(map: &SpecMap) -> Result<(), BuildError> {
	let out_dir = var("OUT_DIR").map_err(BuildError::Var)?;
	let crate_name = var("CARGO_PKG_NAME").map_err(BuildError::Var)?;
	let path = {
		let mut buf = PathBuf::from(out_dir);
		let hash = {
			let mut state = FxHasher::default();
			for decl in map.decls.values() {
				decl.hash(&mut state);
			}
			state.finish()
		};
		buf.push(format!("rust_winelib_{crate_name}_{hash:016x}.spec"));
		buf
	};
	let mut f = File::create(&path).map_err(BuildError::SpecFile)?;
	map.write_to(&mut f).map_err(BuildError::SpecFile)?;
	println!("cargo::rustc-link-arg={}", path.display());
	Ok(())
}

pub fn spec_from_path(path: &str) {
	println!("cargo::rustc-link-arg={path}");
}

pub fn link_wine_rt() {
	println!("cargo::rustc-link-lib=winecrt0");
	println!("cargo::rustc-link-lib=kernel32");
}

pub fn keep_wine_symbols() -> Result<(), VarError> {
	let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
	path.push("link_wine.map");
	println!("cargo::rustc-link-arg=-Wl,--version-script={}", path.display());
	Ok(())
}

#[derive(Clone, Copy)]
pub enum Spec<'a> {
	Map(&'a SpecMap),
	Path(&'a str),
}

#[derive(Default)]
pub struct SpecMap {
	decls: FxHashMap<(Ordinal, Str), spec::Decl>,
}

impl SpecMap {
	pub fn new() -> Self {
		Default::default()
	}

	pub fn write_to<W: ?Sized + Write>(&self, w: &mut W) -> IoResult<()> {
		for ((ordinal, export_name), decl) in &self.decls {
			if let Some(ordinal) = ordinal {
				write!(w, "{ordinal} ")
			} else {
				write!(w, "@ ")
			}?;
			writeln!(w, "{}", decl.display(export_name))?;
		}
		Ok(())
	}

	pub fn decl_fn(
		&mut self,
		ordinal: Ordinal, export_name: Str,
		ty: FuncType, flags: Flags, args: Array<Arg>, handler: Option<Str>,
	) -> &mut Self {
		self.decls.insert(
			(ordinal, export_name),
			spec::Decl::Function {
				ty,
				flags,
				args,
				handler,
			},
		);
		self
	}

	pub fn decl_var(
		&mut self,
		ordinal: Ordinal, export_name: Str,
		flags: Flags, data: Option<Str>,
	) -> &mut Self {
		self.decls.insert(
			(ordinal, export_name),
			spec::Decl::Variable {
				flags,
				data,
			}
		);
		self
	}

	pub fn decl_extern(
		&mut self,
		ordinal: Ordinal, export_name: Str,
		flags: Flags, symbol_name: Option<Str>,
	) -> &mut Self {
		self.decls.insert(
			(ordinal, export_name),
			spec::Decl::Extern {
				flags,
				symbol_name,
			}
		);
		self
	}

	pub fn decl_stub(
		&mut self,
		ordinal: Ordinal, export_name: Str,
		flags: Flags, args: Option<Array<Arg>>,
	) -> &mut Self {
		self.decls.insert(
			(ordinal, export_name),
			spec::Decl::Stub {
				flags,
				args,
			}
		);
		self
	}

	pub fn decl_equate(
		&mut self,
		ordinal: Ordinal, export_name: Str,
		flags: Flags, data: Str,
	) -> &mut Self {
		self.decls.insert(
			(ordinal, export_name),
			spec::Decl::Equate {
				flags,
				data,
			}
		);
		self
	}
}

#[derive(Debug)]
pub enum BuildError {
	Var(VarError),
	SpecFile(IoError),
}

impl fmt::Display for BuildError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Var(e) => write!(f, "failed to get environment variable: {e}"),
			Self::SpecFile(e) => write!(f, "spec file error: {e}"),
		}
	}
}

pub type Ordinal = Option<usize>;

type Array<T> = Box<[T]>;
type Str = Box<str>;
