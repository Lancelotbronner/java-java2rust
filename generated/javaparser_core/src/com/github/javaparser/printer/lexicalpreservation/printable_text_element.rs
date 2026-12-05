use crate::com::github::javaparser::printer::lexicalpreservation::*;

pub trait PrintableTextElement {
	fn accept(&self, visitor: &LexicalPreservingVisitor);
}