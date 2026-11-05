use java::io::StringWriter;

pub struct LexicalPreservingVisitor {
	writer: java::io::StringWriter,
}

impl LexicalPreservingVisitor {
	pub fn new() -> crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_visitor::LexicalPreservingVisitor {
		let mut self_ = LexicalPreservingVisitor::new(StringWriter::new());
		self_
	}

	pub fn new(writer: &java::io::StringWriter) -> crate::com::github::javaparser::printer::lexicalpreservation::lexical_preserving_visitor::LexicalPreservingVisitor {
		let mut self_ = LexicalPreservingVisitor {
			writer: null,
		};

		self_.writer = writer;
		self_
	}

	pub fn visit(&self, child: &crate::com::github::javaparser::printer::lexicalpreservation::child_text_element::ChildTextElement) {
		child.accept(self);
	}

	pub fn visit(&self, token: &crate::com::github::javaparser::printer::lexicalpreservation::token_text_element::TokenTextElement) {
		self.writer.append(&token.get_text());
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.writer.toString();
	}
}