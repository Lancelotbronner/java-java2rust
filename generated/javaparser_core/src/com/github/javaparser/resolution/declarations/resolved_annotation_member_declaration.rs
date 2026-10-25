use crate::com::github::javaparser::ast::expr::Expression;

/// @author Federico Tomassetti
pub trait ResolvedAnnotationMemberDeclaration: com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration {
	fn get_default_value(&self) -> com::github::javaparser::ast::expr::expression::Expression;
}