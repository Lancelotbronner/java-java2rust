use crate::com::github::javaparser::resolution::declarations::ResolvedMethodDeclaration;
use crate::com::github::javaparser::resolution::model::SymbolReference;
use crate::com::github::javaparser::resolution::types::ResolvedType;
use java::util::List;

pub trait MethodResolutionCapability {
	fn solve_method(&self, name: String, arguments_types: Vec<com::github::javaparser::resolution::types::resolved_type::ResolvedType>, static_only: bool) -> com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
}