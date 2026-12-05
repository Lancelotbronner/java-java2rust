use crate::com::github::javaparser::javadoc::description::*;
use java::lang::*;

/// An element of a description: either an inline tag or a piece of text.
/// <p>
/// So for example {@code a text} or <code>{@link String}</code> could be valid description elements.
pub trait JavadocDescriptionElement {
	fn to_text(&self) -> String;
}