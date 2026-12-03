use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;

/// @author Federico Tomassetti
pub trait ObjectProvider {
	fn object(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;

	fn by_name(&self, qname: &java::lang::String) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
}