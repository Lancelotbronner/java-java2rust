use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::lang::reflect::Field;
use java::lang::reflect::Modifier;

/// @author Federico Tomassetti
pub struct ReflectionFieldDeclaration {
	field: java::lang::reflect::Field,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	r#type: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl ReflectionFieldDeclaration {
	pub fn new(field: &java::lang::reflect::Field, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_field_declaration::ReflectionFieldDeclaration {
		let mut self_ = ReflectionFieldDeclaration {
			field: null,
			type_solver: null,
			r#type: null,
		};

		self_.field = field;
		self_.typeSolver = type_solver;
		self_.type = self_.calc_type();
		self_
	}

	fn new(field: &java::lang::reflect::Field, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_field_declaration::ReflectionFieldDeclaration {
		let mut self_ = ReflectionFieldDeclaration {
			field: null,
			type_solver: null,
			r#type: null,
		};

		self_.field = field;
		self_.typeSolver = type_solver;
		self_.type = r#type;
		self_
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.r#type;
	}

	fn calc_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		// TODO consider interfaces, enums, primitive types, arrays
		return ReflectionFactory::type_usage_for(&self.field.getGenericType(), self.type_solver)?;
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.field.getName();
	}

	pub fn is_static(&self) -> bool {
		return Modifier::isStatic(&self.field.getModifiers());
	}

	pub fn is_volatile(&self) -> bool {
		return Modifier::isVolatile(&self.field.getModifiers());
	}

	pub fn is_field(&self) -> bool {
		return true;
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		return ReflectionFactory::type_declaration_for(&self.field.getDeclaringClass(), self.type_solver)?;
	}

	pub fn replace_type(&self, field_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration {
		return ReflectionFieldDeclaration::new(self.field, self.type_solver, field_type);
	}

	pub fn is_parameter(&self) -> bool {
		return false;
	}

	pub fn is_type(&self) -> bool {
		return false;
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return ReflectionFactory::modifiers_to_access_level(&self.field.getModifiers());
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration for ReflectionFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for ReflectionFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for ReflectionFieldDeclaration {}