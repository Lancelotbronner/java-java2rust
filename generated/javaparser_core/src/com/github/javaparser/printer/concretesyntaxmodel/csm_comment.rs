use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;

pub struct CsmComment;

impl CsmComment {
	fn process(comment: &Comment, printer: &SourcePrinter) {
		let content: String = printer.normalize_eol_in_text_block(&comment.get_content());
		printer.print(&comment.get_header());
		printer.print(content);
		printer.println(&comment.get_footer());
	}

	pub fn pretty_print(&self, node: &Node, printer: &SourcePrinter) {
		node.get_comment().ifPresent(|c| CsmComment::process(c, printer));
	}
}

impl CsmElement for CsmComment {}