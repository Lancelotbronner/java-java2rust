use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::reflect::Modifier;
// use javassist::CtField;  // no such package in this run
// use javassist::bytecode::BadBytecode;  // no such package in this run
// use javassist::bytecode::SignatureAttribute;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistFieldDeclaration {
	ct_field: /* Java */ CtField,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavassistFieldDeclaration {
	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let r0 = 'try0: {
			let mut signature: String = self.ct_field.get_generic_signature();
			if signature == null {
				signature = self.ct_field.get_signature();
			}
			let generic_signature_type: SignatureAttribute.Type = SignatureAttribute.to_type_signature(signature);
			return JavassistUtils::signature_type_to_type(generic_signature_type, self.type_solver, self.declaring_type() as ResolvedTypeParametrizable);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<BadBytecode>(e) => {
				break 'try0 Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return JavassistUtils::signature_type_to_type(generic_signature_type, self.type_solver, self.declaring_type() as ResolvedTypeParametrizable);
			}
		}
	}

	pub fn is_static(&self) -> bool {
		return Modifier::is_static(&self.ct_field.get_modifiers());
	}

	pub fn is_volatile(&self) -> bool {
		return Modifier::is_volatile(&self.ct_field.get_modifiers());
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.ct_field.get_name();
	}

	pub fn is_field(&self) -> bool {
		return true;
	}

	pub fn is_parameter(&self) -> bool {
		return false;
	}

	pub fn is_type(&self) -> bool {
		return false;
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return JavassistFactory::modifiers_to_access_level(&self.ct_field.get_modifiers());
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		return JavassistFactory::to_type_declaration(&self.ct_field.get_declaring_class(), self.type_solver);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration for JavassistFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavassistFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavassistFieldDeclaration {}