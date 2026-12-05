use crate::com::github::javaparser::resolution::declarations::*;
use java::util::List;

/// @author Federico Tomassetti
pub trait ResolvedAnnotationDeclaration: ResolvedReferenceTypeDeclaration {
	fn is_annotation(&self) -> bool {
		return true;
	}

	fn as_annotation(&self) -> ResolvedAnnotationDeclaration {
		return self;
	}

	fn get_annotation_members(&self) -> List;

	fn is_inheritable(&self) -> bool;
}