use javaparser_core::com::github::javaparser::ast::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedArrayType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedVoidType;
use java::lang::reflect::Modifier;
// use javassist::CtClass;  // no such package in this run
// use javassist::NotFoundException;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistFactory;

impl JavassistFactory {
	fn modifiers_to_access_level(modifiers: i32) -> AccessSpecifier {
		if Modifier::isPublic(modifiers) {
			return AccessSpecifier::PUBLIC;
		}
		if Modifier::isProtected(modifiers) {
			return AccessSpecifier::PROTECTED;
		}
		if Modifier::isPrivate(modifiers) {
			return AccessSpecifier::PRIVATE;
		}
		return AccessSpecifier::NONE;
	}
}