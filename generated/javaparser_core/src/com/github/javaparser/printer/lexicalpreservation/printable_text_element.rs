pub trait PrintableTextElement {
	fn accept(&self, visitor: &com::github::javaparser::printer::lexicalpreservation::lexical_preserving_visitor::LexicalPreservingVisitor);
}