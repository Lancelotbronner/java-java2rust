use crate::com::github::javaparser::symbolsolver::logic::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;

/// @author Federico Tomassetti
pub trait ObjectProvider {
	fn object(&self) -> ResolvedReferenceType;

	fn by_name(&self, qname: &String) -> ResolvedReferenceType;
}