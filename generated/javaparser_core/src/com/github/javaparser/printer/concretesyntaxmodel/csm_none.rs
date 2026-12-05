use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;

pub struct CsmNone;

impl CsmNone {
	pub fn pretty_print(&self, node: &Node, printer: &SourcePrinter) {}
}

impl CsmElement for CsmNone {}