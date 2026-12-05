use crate::com::github::javaparser::printer::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;

/// Printer interface defines the API for a printer.
/// A printer outputs the AST as formatted Java source code.
pub trait Printer {
	fn print(&self, node: &Node) -> String;
}