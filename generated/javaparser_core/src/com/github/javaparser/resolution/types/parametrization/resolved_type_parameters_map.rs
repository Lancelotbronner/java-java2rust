use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable;
use java::util;

/// A map of values associated to TypeParameters.
/// @author Federico Tomassetti
pub struct ResolvedTypeParametersMap {
	name_to_value: java::util::Map,
	name_to_declaration: java::util::Map,
}

impl ResolvedTypeParametersMap {
	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<ResolvedTypeParametersMap>(o)) {
			return false;
		}
		let that: ResolvedTypeParametersMap = o as ResolvedTypeParametersMap;
		return self.name_to_value.equals(that.nameToValue) && self.name_to_declaration.equals(that.nameToDeclaration);
	}

	pub fn hash_code(&self) -> i32 {
		return self.name_to_value.hashCode();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "TypeParametersMap{" + "nameToValue=" + self.name_to_value + '}';
	}

	pub fn empty() -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap {
		return Builder::new().build();
	}

	fn new(name_to_value: &java::util::Map, name_to_declaration: &java::util::Map) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap {
		let mut self_ = ResolvedTypeParametersMap {
			name_to_value: null,
			name_to_declaration: null,
		};

		self_.nameToValue = HashMap::new();
		self_.nameToValue.putAll(name_to_value);
		self_.nameToDeclaration = HashMap::new();
		self_.nameToDeclaration.putAll(name_to_declaration);
		self_
	}

	pub fn get_value(&self, type_parameter: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let qualified_name: String = type_parameter.get_qualified_name();
		if self.name_to_value.containsKey(qualified_name) {
			return self.name_to_value.get(qualified_name);
		}
		return ResolvedTypeVariable::new(type_parameter);
	}

	pub fn get_value_by_signature(&self, signature: &java::lang::String) -> java::util::Optional {
		if self.name_to_value.containsKey(signature) {
			return Optional::of(&self.name_to_value.get(signature));
		}
		return Optional::empty();
	}

	pub fn get_names(&self) -> java::util::List {
		return ArrayList::new(&self.name_to_value.keySet());
	}

	pub fn get_types(&self) -> java::util::List {
		return ArrayList::new(&self.name_to_value.values());
	}

	pub fn to_builder(&self) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::Builder {
		return Builder::new(self.name_to_value, self.name_to_declaration);
	}

	pub fn is_empty(&self) -> bool {
		return self.name_to_value.isEmpty();
	}

	pub fn replace_all(&self, r#type: &mut crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let inferred_types: Map = HashMap::new();
		for type_parameter_declaration in self.nameToDeclaration.values() {
			r#type = r#type.replace_type_variables(type_parameter_declaration, &self.get_value(type_parameter_declaration), inferred_types);
		}
		return r#type;
	}
}

pub struct Builder {
	name_to_value: java::util::Map,
	name_to_declaration: java::util::Map,
}

impl Builder {
	pub fn new() -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::Builder {
		let mut self_ = Builder {
			name_to_value: null,
			name_to_declaration: null,
		};

		self_.name_to_value = HashMap::new();
		self_.name_to_declaration = HashMap::new();
		self_
	}

	fn new(name_to_value: &java::util::Map, name_to_declaration: &java::util::Map) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::Builder {
		let mut self_ = Builder {
			name_to_value: null,
			name_to_declaration: null,
		};

		self_.nameToValue = HashMap::new();
		self_.nameToValue.putAll(name_to_value);
		self_.nameToDeclaration = HashMap::new();
		self_.nameToDeclaration.putAll(name_to_declaration);
		self_
	}

	pub fn build(&self) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::ResolvedTypeParametersMap {
		return ResolvedTypeParametersMap::new(self.name_to_value, self.name_to_declaration);
	}

	pub fn set_value(&self, type_parameter: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, value: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::parametrization::resolved_type_parameters_map::Builder {
		// TODO: we shouldn't just silently overwrite existing types!
		let qualified_name: String = type_parameter.get_qualified_name();
		self.name_to_value.put(qualified_name, value);
		self.name_to_declaration.put(qualified_name, type_parameter);
		return self;
	}
}