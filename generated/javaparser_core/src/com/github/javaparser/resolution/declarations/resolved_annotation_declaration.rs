use java::util::List;

/// @author Federico Tomassetti
pub trait ResolvedAnnotationDeclaration: com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration {
	fn is_annotation(&self) -> bool {
		return true;
	}

	fn as_annotation(&self) -> com::github::javaparser::resolution::declarations::resolved_annotation_declaration::ResolvedAnnotationDeclaration {
		return self;
	}

	fn get_annotation_members(&self) -> Vec<com::github::javaparser::resolution::declarations::resolved_annotation_member_declaration::ResolvedAnnotationMemberDeclaration>;

	fn is_inheritable(&self) -> bool;
}