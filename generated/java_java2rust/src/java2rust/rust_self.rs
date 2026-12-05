use crate::java2rust::*;
use java::lang::*;
// use org::jspecify::annotations::NonNull;  // no such package in this run
use java::util::function::Supplier;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct RustSelf {
	template: String,
	is_mut: bool,
	r#mut: Supplier,
}

impl RustSelf {
	pub fn to_string(&self) -> String {
		return self.template;
	}
}

pub static OWNED: RustSelf = RustSelf::new("self", true, || crate::java2rust::rust_self::OWNED);

pub static REF: RustSelf = RustSelf::new("&self", false, || crate::java2rust::rust_self::MUT);

pub static MUT: RustSelf = RustSelf::new("&mut self", true, || crate::java2rust::rust_self::MUT);