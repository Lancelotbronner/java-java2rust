use crate::com::github::javaparser::resolution::declarations::*;
use crate::com::github::javaparser::ast::expr::expression::Expression;

/// @author Federico Tomassetti
pub trait ResolvedAnnotationMemberDeclaration: ResolvedValueDeclaration {
	fn get_default_value(&self) -> Expression;
}