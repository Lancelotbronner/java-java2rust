use crate::com::github::javaparser::ast::validator::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter;

/// A validator that uses a visitor for validation.
/// This class is the visitor too.
/// Implement the "visit" methods you want to use for validation.
pub trait VisitorValidator: VoidVisitorAdapter {
	fn accept(&self, node: &Node, problem_reporter: &ProblemReporter);
}

pub struct VisitorValidator {
	base: VoidVisitorAdapter,
}

impl VoidVisitorAdapter for VisitorValidator {
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
}

impl VisitorValidator for VisitorValidator {
	fn accept(&self, node: &Node, problem_reporter: &ProblemReporter) { node.accept(self, problem_reporter) }
}

impl Validator for VisitorValidator {}

impl TypedValidator for VisitorValidator {}

impl java::util::function::BiConsumer for VisitorValidator {}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for VisitorValidator {}