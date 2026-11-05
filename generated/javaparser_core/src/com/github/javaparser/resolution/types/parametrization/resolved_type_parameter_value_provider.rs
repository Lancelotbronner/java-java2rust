use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard;
use java::util::Optional;

/// @author Federico Tomassetti
pub trait ResolvedTypeParameterValueProvider {
	/// Calculate the value for the given type parameter.
	/// It could be inherited.
	fn type_param_value(&self, type_parameter_declaration: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> java::util::Optional;

	/// Replace the type typeParametersValues present in the given type with the ones for which this type
	/// has a value.
	fn use_this_type_parameters_on_the_given_type(&self, r#type: &mut crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if r#type.is_type_variable() {
			let type_parameter: ResolvedTypeParameterDeclaration = r#type.as_type_parameter()?;
			if type_parameter.declared_on_type() {
				let type_param: Optional = self.type_param_value(type_parameter);
				if type_param.isPresent() {
					let resolved_type_param: ResolvedType = type_param.get();
					// super T"
					if resolved_type_param.is_wildcard() && (!resolved_type_param.as_wildcard()?.equals(crate::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard::UNBOUNDED) && r#type.equals(&resolved_type_param.as_wildcard()?.get_bounded_type()?)) {
						return r#type;
					}
					r#type = resolved_type_param;
				}
			}
		}
		if r#type.is_wildcard() && r#type.as_wildcard()?.is_bounded() {
			if r#type.as_wildcard()?.is_extends() {
				return ResolvedWildcard::extends_bound(&self.use_this_type_parameters_on_the_given_type(&r#type.as_wildcard()?.get_bounded_type()?)?);
			}
			return ResolvedWildcard::super_bound(&self.use_this_type_parameters_on_the_given_type(&r#type.as_wildcard()?.get_bounded_type()?)?);
		}
		if r#type.is_reference_type() {
			r#type = r#type.as_reference_type()?.transform_type_parameters(self::useThisTypeParametersOnTheGivenType);
		}
		return r#type;
	}

	fn get_generic_parameter_by_name(&self, name: &java::lang::String) -> java::util::Optional;
}