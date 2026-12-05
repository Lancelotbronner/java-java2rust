use crate::com::github::javaparser::ast::node_types::*;
use java::lang::*;

/// Node with a declaration representable as a String.
/// @author Federico Tomassetti
/// @since July 2014
pub trait NodeWithDeclaration {
	/// As {@link NodeWithDeclaration#getDeclarationAsString(boolean, boolean, boolean)} including
	/// the modifiers, the throws clause and the parameters with both type and name.
	/// @return String representation of declaration
	fn get_declaration_as_string(&self) -> String {
		return self.get_declaration_as_string(true, true, true);
	}

	/// As {@link NodeWithDeclaration#getDeclarationAsString(boolean, boolean, boolean)} including
	/// the parameters with both type and name. The method declaration is returned without comment.
	/// @param includingModifiers flag to include the modifiers (if present) in the string produced
	/// @param includingThrows flag to include the throws clause (if present) in the string produced
	/// @return String representation of declaration based on parameter flags
	fn get_declaration_as_string(&self, including_modifiers: bool, including_throws: bool) -> String {
		return self.get_declaration_as_string(including_modifiers, including_throws, true);
	}

	/// A simple representation of the element declaration.
	/// It should fit one string.
	/// @param includingModifiers flag to include the modifiers (if present) in the string produced
	/// @param includingThrows flag to include the throws clause (if present) in the string produced
	/// @param includingParameterName flag to include the parameter name (while the parameter type is always included) in
	/// the string produced
	/// @return String representation of declaration based on parameter flags
	fn get_declaration_as_string(&self, including_modifiers: bool, including_throws: bool, including_parameter_name: bool) -> String;
}