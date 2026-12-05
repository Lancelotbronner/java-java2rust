use crate::com::github::javaparser::resolution::declarations::*;
use crate::com::github::javaparser::ast::access_specifier::AccessSpecifier;

/// Anything which can have an AccessSpecifier.
/// @author Federico Tomassetti
/// @see AccessSpecifier
pub trait HasAccessSpecifier {
	/// The access specifier of this element.
	fn access_specifier(&self) -> AccessSpecifier;
}