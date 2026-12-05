use crate::com::github::javaparser::resolution::model::typesystem::*;
use java::lang::*;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::types::*;
use java::util::Map;
use java::util::function::Function;

pub struct LazyType {
	concrete: ResolvedType,
	provider: Function,
}

impl LazyType {
	pub fn new(provider: &Function) -> LazyType {
		let mut self_ = LazyType {
			concrete: null,
			provider: null,
		};

		self_.provider = provider;
		self_
	}

	pub fn get_type(&mut self) -> ResolvedType {
		if self.concrete == null {
			self.concrete = self.provider.apply(null);
		}
		return self.concrete;
	}

	pub fn is_array(&mut self) -> bool {
		return self.get_type().is_array();
	}

	pub fn array_level(&mut self) -> i32 {
		return self.get_type().array_level();
	}

	pub fn is_primitive(&mut self) -> bool {
		return self.get_type().is_primitive();
	}

	pub fn is_null(&mut self) -> bool {
		return self.get_type().is_null();
	}

	pub fn is_reference(&mut self) -> bool {
		return self.get_type().is_reference();
	}

	pub fn is_reference_type(&mut self) -> bool {
		return self.get_type().is_reference_type();
	}

	pub fn is_void(&mut self) -> bool {
		return self.get_type().is_void();
	}

	pub fn is_type_variable(&mut self) -> bool {
		return self.get_type().is_type_variable();
	}

	pub fn is_wildcard(&mut self) -> bool {
		return self.get_type().is_wildcard();
	}

	pub fn as_array_type(&mut self) -> ResolvedArrayType {
		return self.get_type().as_array_type()?;
	}

	pub fn as_reference_type(&mut self) -> ResolvedReferenceType {
		return self.get_type().as_reference_type()?;
	}

	pub fn as_type_parameter(&mut self) -> ResolvedTypeParameterDeclaration {
		return self.get_type().as_type_parameter()?;
	}

	pub fn as_type_variable(&mut self) -> ResolvedTypeVariable {
		return self.get_type().as_type_variable()?;
	}

	pub fn as_primitive(&mut self) -> ResolvedPrimitiveType {
		return self.get_type().as_primitive()?;
	}

	pub fn as_wildcard(&mut self) -> ResolvedWildcard {
		return self.get_type().as_wildcard()?;
	}

	pub fn describe(&mut self) -> String {
		return self.get_type().describe();
	}

	pub fn replace_type_variables(&mut self, tp: &ResolvedTypeParameterDeclaration, replaced: &ResolvedType, inferred_types: &Map) -> ResolvedType {
		return self.get_type().replace_type_variables(tp, replaced, inferred_types);
	}

	pub fn replace_type_variables(&mut self, tp: &ResolvedTypeParameterDeclaration, replaced: &ResolvedType) -> ResolvedType {
		return self.get_type().replace_type_variables(tp, replaced);
	}

	pub fn is_assignable_by(&mut self, other: &ResolvedType) -> bool {
		return self.get_type().is_assignable_by(other);
	}
}

impl ResolvedType for LazyType {}