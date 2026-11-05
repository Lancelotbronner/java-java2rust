// use org::jspecify::annotations::NonNull;  // no such package in this run

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct RustVisibility {
	r#in: java::lang::String,
}

impl RustVisibility {
	pub fn r#pub(is_public: bool) -> crate::java2rust::rust_visibility::RustVisibility {
		return if is_public { self.PUB } else { self.INFERRED };
	}

	pub fn to_string(&self) -> java::lang::String {
		if self == self.INFERRED {
			return "";
		}
		if self == self.PUB {
			return "pub ";
		}
		return "pub(in %s) ".formatted(self.r#in);
	}
}

pub static INFERRED: crate::java2rust::rust_visibility::RustVisibility = RustVisibility::new("");

pub static PUB: crate::java2rust::rust_visibility::RustVisibility = RustVisibility::new("crate");