use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::printer::Printer;

pub struct DefaultLexicalPreservingPrinter;

impl DefaultLexicalPreservingPrinter {
	/// Print a Node into a String, preserving the lexical information.
	pub fn print(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::String {
		let visitor: LexicalPreservingVisitor = LexicalPreservingVisitor::new();
		/* final */ let node_text: NodeText = LexicalPreservingPrinter::get_or_create_node_text(node);
		node_text.get_elements().forEach(|element| element.accept(visitor));
		return visitor.to_string();
	}
}

impl crate::com::github::javaparser::printer::printer::Printer for DefaultLexicalPreservingPrinter {}