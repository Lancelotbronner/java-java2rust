use crate::com::github::javaparser::printer::lexicalpreservation::*;
use java::lang::*;
use java::io::StringWriter;

pub struct LexicalPreservingVisitor {
	writer: StringWriter,
}

impl LexicalPreservingVisitor {
	pub fn new() -> LexicalPreservingVisitor {
		LexicalPreservingVisitor::new(StringWriter::new())
	}

	pub fn new(writer: &StringWriter) -> LexicalPreservingVisitor {
		let mut self_ = LexicalPreservingVisitor {
			writer: null,
		};

		self_.writer = writer;
		self_
	}

	pub fn visit(&self, child: &ChildTextElement) {
		child.accept(self);
	}

	pub fn visit(&self, token: &TokenTextElement) {
		self.writer.append(&token.get_text());
	}

	pub fn to_string(&self) -> String {
		return self.writer.toString();
	}
}