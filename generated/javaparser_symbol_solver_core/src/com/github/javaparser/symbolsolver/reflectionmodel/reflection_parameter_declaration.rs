use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::Objects;

/// @author Federico Tomassetti
pub struct ReflectionParameterDeclaration {
	r#type: java::lang::Class,
	generic_type: java::lang::reflect::Type,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	variadic: bool,
	name: java::lang::String,
}

impl ReflectionParameterDeclaration {
	pub fn new(r#type: &java::lang::Class, generic_type: &java::lang::reflect::Type, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, variadic: bool, name: &java::lang::String) -> crate::com::github::javaparser::symbolsolver::reflectionmodel::reflection_parameter_declaration::ReflectionParameterDeclaration {
		let mut self_ = ReflectionParameterDeclaration {
			r#type: null,
			generic_type: null,
			type_solver: null,
			variadic: false,
			name: null,
		};

		self_.type = r#type;
		self_.genericType = generic_type;
		self_.typeSolver = type_solver;
		self_.variadic = variadic;
		self_.name = name;
		self_
	}

	/// @return the name, which can be potentially null
	pub fn get_name(&self) -> java::lang::String {
		return self.name;
	}

	pub fn has_name(&self) -> bool {
		return self.name != null;
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.getClass().getSimpleName() + "{" + "type=" + self.r#type + ", name=" + self.name + '}';
	}

	pub fn is_field(&self) -> bool {
		return false;
	}

	pub fn is_parameter(&self) -> bool {
		return true;
	}

	pub fn is_variadic(&self) -> bool {
		return self.variadic;
	}

	pub fn is_type(&self) -> bool {
		return false;
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return ReflectionFactory::type_usage_for(self.generic_type, self.type_solver)?;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ReflectionParameterDeclaration = o as ReflectionParameterDeclaration;
		return self.variadic == that.variadic && Objects::equals(self.r#type, that.type) && Objects::equals(self.generic_type, that.genericType) && Objects::equals(self.type_solver, that.typeSolver) && Objects::equals(self.name, that.name);
	}

	pub fn hash_code(&self) -> i32 {
		return Objects::hash(self.r#type, self.generic_type, self.type_solver, self.variadic, self.name);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration for ReflectionParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for ReflectionParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for ReflectionParameterDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for ReflectionParameterDeclaration {}