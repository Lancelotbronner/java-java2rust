use java::util::Objects;
use java::util::List;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct RustPath {
	value: java::lang::String,
}

impl RustPath {
	pub fn root(name: &java::lang::String) -> crate::java2rust::rust_path::RustPath {
		return RustPath::new(&Java2Rust::escape_keyword(name));
	}

	pub fn rooted(segments: &java::util::List) -> crate::java2rust::rust_path::RustPath {
		return RustPath::new(&String::join("::", &segments.stream().map(|segment| if segment.equals("crate") { segment } else { Java2Rust::escape_keyword(segment) }).to_list()));
	}

	pub fn child(&self, name: &java::lang::String) -> crate::java2rust::rust_path::RustPath {
		return RustPath::new(self.value + "::" + Java2Rust::escape_keyword(name));
	}

	pub fn child_path(&self, path: &crate::java2rust::rust_path::RustPath) -> crate::java2rust::rust_path::RustPath {
		return RustPath::new(self.value + "::" + path.value);
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.value;
	}
}