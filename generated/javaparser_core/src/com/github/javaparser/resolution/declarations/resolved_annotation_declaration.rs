use java::util::List;

/// @author Federico Tomassetti
pub trait ResolvedAnnotationDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
	fn is_annotation(&self) -> bool {
		return true;
	}

	fn as_annotation(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration {
		return self;
	}

	fn get_annotation_members(&self) -> java::util::List;

	fn is_inheritable(&self) -> bool;
}