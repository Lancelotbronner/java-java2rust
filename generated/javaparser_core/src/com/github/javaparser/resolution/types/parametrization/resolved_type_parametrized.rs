use crate::com::github::javaparser::resolution::types::parametrization::*;

/// Something which can have values for TypeParameters.
/// @author Federico Tomassetti
pub trait ResolvedTypeParametrized {
	fn type_parameters_map(&self) -> ResolvedTypeParametersMap;
}