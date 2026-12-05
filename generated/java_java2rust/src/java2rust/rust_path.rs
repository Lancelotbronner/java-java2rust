use crate::java2rust::*;
use java::lang::*;
use java::util::Objects;
use java::util::List;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct RustPath {
	value: String,
}

impl RustPath {
	pub fn root(name: &String) -> RustPath {
		return RustPath::new(&Java2Rust::escape_keyword(name));
	}

	pub fn rooted(segments: &List) -> RustPath {
		return RustPath::new(&String::join("::", &segments.stream().map(|segment| if segment.equals("crate") { segment } else { Java2Rust::escape_keyword(segment) }).to_list()));
	}

	pub fn child(&self, name: &String) -> RustPath {
		return RustPath::new(self.value + "::" + Java2Rust::escape_keyword(name));
	}

	pub fn child_path(&self, path: &RustPath) -> RustPath {
		return RustPath::new(self.value + "::" + path.value);
	}

	pub fn to_string(&self) -> String {
		return self.value;
	}
}