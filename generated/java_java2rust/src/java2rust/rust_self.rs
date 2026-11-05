// use org::jspecify::annotations::NonNull;  // no such package in this run
use java::util::function::Supplier;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct RustSelf {
	template: java::lang::String,
	is_mut: bool,
	r#mut: java::util::function::Supplier,
}

impl RustSelf {
	pub fn to_string(&self) -> java::lang::String {
		return self.template;
	}
}

pub static OWNED: crate::java2rust::rust_self::RustSelf = RustSelf::new("self", true, || crate::java2rust::rust_self::RustSelf::OWNED);

pub static REF: crate::java2rust::rust_self::RustSelf = RustSelf::new("&self", false, || crate::java2rust::rust_self::RustSelf::MUT);

pub static MUT: crate::java2rust::rust_self::RustSelf = RustSelf::new("&mut self", true, || crate::java2rust::rust_self::RustSelf::MUT);