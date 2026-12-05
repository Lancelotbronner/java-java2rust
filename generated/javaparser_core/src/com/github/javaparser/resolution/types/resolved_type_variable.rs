use crate::com::github::javaparser::resolution::types::*;
use java::lang::*;
use crate::com::github::javaparser::resolution::context::Context;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use java::util::List;
use java::util::Map;

/// From JLS 4.4: A type variable is introduced by the declaration of a type parameter of a generic class,
/// interface, method, or constructor (§8.1.2, §9.1.2, §8.4.4, §8.8.4).
/// @author Federico Tomassetti
pub struct ResolvedTypeVariable {
	type_parameter: ResolvedTypeParameterDeclaration,
}

impl ResolvedTypeVariable {
	pub fn new(type_parameter: &ResolvedTypeParameterDeclaration) -> ResolvedTypeVariable {
		let mut self_ = ResolvedTypeVariable {
			type_parameter: null,
		};

		self_.typeParameter = type_parameter;
		self_
	}

	pub fn to_string(&self) -> String {
		return "TypeVariable {" + self.type_parameter.toString() + "}";
	}

	pub fn qualified_name(&self) -> String {
		return self.typeParameter.get_qualified_name();
	}

	pub fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ResolvedTypeVariable = o as ResolvedTypeVariable;
		if !self.type_parameter.get_name().equals(&that.typeParameter.get_name()) {
			return false;
		}
		if self.type_parameter.declared_on_type() != that.typeParameter.declared_on_type() {
			return false;
		}
		if self.type_parameter.declared_on_method() != that.typeParameter.declared_on_method() {
			return false;
		}
		return true;
	}

	pub fn hash_code(&self) -> i32 {
		return self.type_parameter.hashCode();
	}

	pub fn is_array(&self) -> bool {
		return false;
	}

	pub fn replace_type_variables(&self, tp_to_be_replaced: &ResolvedTypeParameterDeclaration, replaced: &ResolvedType, inferred_types: &Map) -> ResolvedType {
		if tp_to_be_replaced.get_name().equals(&self.typeParameter.get_name()) {
			inferred_types.put(&self.as_type_parameter(), replaced);
			return replaced;
		}
		return self;
	}

	pub fn is_reference_type(&self) -> bool {
		return false;
	}

	pub fn describe(&self) -> String {
		return self.type_parameter.get_name();
	}

	pub fn as_type_parameter(&self) -> ResolvedTypeParameterDeclaration {
		return self.type_parameter;
	}

	pub fn as_type_variable(&self) -> ResolvedTypeVariable {
		return self;
	}

	pub fn is_type_variable(&self) -> bool {
		return true;
	}

	pub fn is_assignable_by(&self, other: &ResolvedType) -> bool {
		if other.is_type_variable() {
			// we have to compare the type of the bound. For the moment we are focusing solely on the first type.
			if self.type_parameter.has_bound() && other.as_type_variable()?.as_type_parameter().has_bound() {
				return self.type_parameter.get_bounds().get(0).get_type().is_assignable_by(&other.as_type_variable()?.as_type_parameter().get_bounds().get(0).get_type());
			}
			return self.describe().equals(&other.describe());
		}
		return true;
	}

	pub fn mention(&self, type_parameters: &List) -> bool {
		return type_parameters.contains(self.type_parameter);
	}

	// /
	// / Erasure
	// /
	// The erasure of a type variable (§4.4) is the erasure of its leftmost bound.
	// If no bound is declared for a type variable, Object is assumed.
	//
	pub fn erasure(&self) -> ResolvedType {
		if self.type_parameter.is_bounded() {
			return self.type_parameter.get_bounds().get(0).get_type();
		}
		return self.type_parameter.object();
	}

	/*
	     * Returns the resolved type for a type variable.
	     */
	pub fn solve_generic_types(&self, context: &Context) -> ResolvedType {
		return context.solve_generic_type(&self.describe()).orElse(self);
	}

	pub fn to_descriptor(&self) -> String {
		return String::format("L%s;", &self.qualified_name());
	}
}

impl ResolvedType for ResolvedTypeVariable {}