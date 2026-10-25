use crate::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::types::ResolvedType;
use crate::com::github::javaparser::resolution::types::ResolvedWildcard;
use java::util::Optional;

/// @author Federico Tomassetti
pub trait ResolvedTypeParameterValueProvider {
	/// Calculate the value for the given type parameter.
	/// It could be inherited.
	fn type_param_value(&self, type_parameter_declaration: &com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> /* Java */ java::util::Optional /**/;

	/// Replace the type typeParametersValues present in the given type with the ones for which this type
	/// has a value.
	fn use_this_type_parameters_on_the_given_type(&self, type_: &mut com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if type_.is_type_variable() {
			let type_parameter: ResolvedTypeParameterDeclaration = type_.as_type_parameter()?;
			if type_parameter.declared_on_type() {
				let type_param: Optional<ResolvedType> = self.type_param_value(type_parameter);
				if type_param.isPresent() {
					let resolved_type_param: ResolvedType = type_param.get();
					// super T"
					if resolved_type_param.is_wildcard() && (!resolved_type_param.as_wildcard()?.equals(ResolvedWildcard::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard::UNBOUNDED) && type_.equals(&resolved_type_param.as_wildcard()?.get_bounded_type()?)) {
						return type_;
					}
					type_ = resolved_type_param;
				}
			}
		}
		if type_.is_wildcard() && type_.as_wildcard()?.is_bounded() {
			if type_.as_wildcard()?.is_extends() {
				return ResolvedWildcard::extends_bound(&self.use_this_type_parameters_on_the_given_type(&type_.as_wildcard()?.get_bounded_type()?)?);
			}
			return ResolvedWildcard::super_bound(&self.use_this_type_parameters_on_the_given_type(&type_.as_wildcard()?.get_bounded_type()?)?);
		}
		if type_.is_reference_type() {
			type_ = type_.as_reference_type()?.transform_type_parameters(self::useThisTypeParametersOnTheGivenType);
		}
		return type_;
	}

	fn get_generic_parameter_by_name(&self, name: String) -> /* Java */ java::util::Optional /**/;
}