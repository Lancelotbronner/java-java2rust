use crate::com::github::javaparser::symbolsolver::javassistmodel::*;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_array_type::ResolvedArrayType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_void_type::ResolvedVoidType;
use java::lang::reflect::Modifier;
// use javassist::CtClass;  // no such package in this run
// use javassist::NotFoundException;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistFactory;

impl JavassistFactory {
	fn modifiers_to_access_level(modifiers: i32) -> AccessSpecifier {
		if Modifier::isPublic(modifiers) {
			return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Public;
		}
		if Modifier::isProtected(modifiers) {
			return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Protected;
		}
		if Modifier::isPrivate(modifiers) {
			return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private;
		}
		return javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier::None;
	}
}