pub trait PrintableTextElement {
	fn accept(&self, visitor: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_visitor::LexicalPreservingVisitor);
}