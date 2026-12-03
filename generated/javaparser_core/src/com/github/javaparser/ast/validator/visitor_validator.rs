use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter;

/// A validator that uses a visitor for validation.
/// This class is the visitor too.
/// Implement the "visit" methods you want to use for validation.
pub trait VisitorValidator: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter {
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter);
}

pub struct VisitorValidator {
	base: crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for VisitorValidator {
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: A) {
		n.get_members().forEach(|p| p.accept(self, arg));
		n.get_modifiers().forEach(|p| p.accept(self, arg));
		n.get_name().accept(self, arg);
		n.get_annotations().forEach(|p| p.accept(self, arg));
		n.get_comment().ifPresent(|l| l.accept(self, arg));
	}
}

impl crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for VisitorValidator {
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) { node.accept(self, problem_reporter) }
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for VisitorValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for VisitorValidator {}

impl java::util::function::BiConsumer for VisitorValidator {}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for VisitorValidator {}