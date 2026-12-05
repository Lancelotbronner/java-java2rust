use crate::com::github::javaparser::resolution::declarations::*;
use java::lang::*;

/// Declaration of a parameter.
/// @author Federico Tomassetti
pub trait ResolvedParameterDeclaration: ResolvedValueDeclaration {
	fn is_parameter(&self) -> bool {
		return true;
	}

	/// Necessary because parameters obtained through reflection could not have a name.
	fn has_name(&self) -> bool {
		return true;
	}

	fn as_parameter(&self) -> ResolvedParameterDeclaration {
		return self;
	}

	/// Is this parameter declared as variadic?
	fn is_variadic(&self) -> bool;

	/// Describe the type of the parameter. In practice add three dots to the type name
	/// if the parameter is variadic.
	fn describe_type(&self) -> String {
		if self.is_variadic() {
			return self.get_type().as_array_type()?.get_component_type().describe() + "...";
		}
		return self.get_type().describe();
	}
}