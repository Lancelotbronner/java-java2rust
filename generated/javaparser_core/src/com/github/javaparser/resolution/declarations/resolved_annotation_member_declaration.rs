use crate::com::github::javaparser::ast::expr::expression::Expression;

/// @author Federico Tomassetti
pub trait ResolvedAnnotationMemberDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration {
	fn get_default_value(&self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
}