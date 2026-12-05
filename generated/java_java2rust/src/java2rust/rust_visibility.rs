use crate::java2rust::*;
use java::lang::*;
// use org::jspecify::annotations::NonNull;  // no such package in this run

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct RustVisibility {
	r#in: String,
}

impl RustVisibility {
	pub fn r#pub(is_public: bool) -> RustVisibility {
		return if is_public { crate::java2rust::rust_visibility::PUB } else { crate::java2rust::rust_visibility::INFERRED };
	}

	pub fn to_string(&self) -> String {
		if self == crate::java2rust::rust_visibility::INFERRED {
			return "";
		}
		if self == crate::java2rust::rust_visibility::PUB {
			return "pub ";
		}
		return "pub(in %s) ".formatted(self.r#in);
	}
}

pub static INFERRED: RustVisibility = RustVisibility::new("");

pub static PUB: RustVisibility = RustVisibility::new("crate");