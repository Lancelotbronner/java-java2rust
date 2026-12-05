use crate::com::github::javaparser::printer::*;
use java::lang::*;

/// Something that has a printable form. I.e., it can be converted to a user-facing String.
pub trait Stringable {
	fn as_string(&self) -> String;
}