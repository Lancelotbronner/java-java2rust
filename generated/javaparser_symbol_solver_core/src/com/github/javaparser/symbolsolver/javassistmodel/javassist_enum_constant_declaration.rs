use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
// use javassist::CtField;  // no such package in this run
// use javassist::bytecode::AccessFlag;  // no such package in this run

/// @author Federico Tomassetti
pub struct JavassistEnumConstantDeclaration {
	ct_field: /* Unsolved symbol : CtField */ CtField,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	r#type: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl JavassistEnumConstantDeclaration {
	pub fn get_name(&self) -> java::lang::String {
		return self.ct_field.get_name();
	}

	pub fn get_type(&mut self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if self.r#type == null {
			self.r#type = ReferenceTypeImpl::new(JavassistEnumDeclaration::new(&self.ct_field.get_declaring_class(), self.type_solver));
		}
		return self.r#type;
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.getClass().getSimpleName() + "{" + "ctField=" + self.ct_field.get_name() + ", typeSolver=" + self.type_solver + '}';
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_enum_constant_declaration::ResolvedEnumConstantDeclaration for JavassistEnumConstantDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavassistEnumConstantDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavassistEnumConstantDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavassistEnumConstantDeclaration {}