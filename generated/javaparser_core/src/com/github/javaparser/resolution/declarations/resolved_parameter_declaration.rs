/// Declaration of a parameter.
/// @author Federico Tomassetti
pub trait ResolvedParameterDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration {
	fn is_parameter(&self) -> bool {
		return true;
	}

	/// Necessary because parameters obtained through reflection could not have a name.
	fn has_name(&self) -> bool {
		return true;
	}

	fn as_parameter(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_parameter_declaration::ResolvedParameterDeclaration {
		return self;
	}

	/// Is this parameter declared as variadic?
	fn is_variadic(&self) -> bool;

	/// Describe the type of the parameter. In practice add three dots to the type name
	/// if the parameter is variadic.
	fn describe_type(&self) -> java::lang::String {
		if self.is_variadic() {
			return self.get_type().as_array_type()?.get_component_type().describe() + "...";
		}
		return self.get_type().describe();
	}
}