use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::LinkedList;
use java::util::List;

/// Are meta-variables for types - that is, they are special names that allow abstract reasoning about types.
/// To distinguish them from type variables, inference variables are represented with Greek letters, principally α.
/// See JLS 18
/// @author Federico Tomassetti
pub struct InferenceVariable {
	name: java::lang::String,
	type_parameter_declaration: javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration,
}

impl InferenceVariable {
	pub fn instantiate(type_parameter_declarations: &java::util::List) -> java::util::List {
		let inference_variables: List = LinkedList::new();
		for tp in type_parameter_declarations {
			inference_variables.add(&InferenceVariable::unnamed(tp));
		}
		return inference_variables;
	}

	pub fn unnamed(type_parameter_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable {
		return InferenceVariable::new("__unnamed__" + ({ let unnamed_instantiated_ = crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::unnamedInstantiated; crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::unnamedInstantiated += 1; unnamed_instantiated_ }), type_parameter_declaration);
	}

	pub fn new(name: &java::lang::String, type_parameter_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable {
		let mut self_ = InferenceVariable {
			name: null,
			type_parameter_declaration: null,
		};

		self_.name = name;
		self_.typeParameterDeclaration = type_parameter_declaration;
		self_
	}

	pub fn is_inference_variable(&self) -> bool {
		return true;
	}

	pub fn describe(&self) -> java::lang::String {
		return self.name;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: InferenceVariable = o as InferenceVariable;
		if !self.name.equals(that.name) {
			return false;
		}
		return if self.type_parameter_declaration != null { self.type_parameter_declaration.equals(that.typeParameterDeclaration) } else { that.typeParameterDeclaration == null };
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.name.hashCode();
		result = 31 * result + (if self.type_parameter_declaration != null { self.type_parameter_declaration.hashCode() } else { 0 });
		return result;
	}

	pub fn is_assignable_by(&self, other: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if other.equals(self) {
			return true;
		}
		return Err(UnsupportedOperationException::new("We are unable to determine the assignability of an inference variable without knowing the bounds and" + " constraints"));
	}

	pub fn get_type_parameter_declaration(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration {
		if self.type_parameter_declaration == null {
			return Err(IllegalStateException::new("The type parameter declaration was not specified"));
		}
		return self.type_parameter_declaration;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "InferenceVariable{" + "name='" + self.name + '\'' + ", typeParameterDeclaration=" + self.type_parameter_declaration + '}';
	}

	pub fn mention(&self, type_parameters: &java::util::List) -> bool {
		return false;
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for InferenceVariable {}

static unnamedInstantiated: i32 = 0;