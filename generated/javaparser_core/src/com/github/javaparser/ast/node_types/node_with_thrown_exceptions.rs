use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseClassOrInterfaceType;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType;

/// A node that declares the types of exception it throws.
pub trait NodeWithThrownExceptions<N: crate::com::github::javaparser::ast::node::Node> {
	fn set_thrown_exceptions(&self, thrown_exceptions: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn get_thrown_exceptions(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class);

	fn get_thrown_exception(&self, i: i32) -> crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType {
		return self.get_thrown_exceptions().get(i);
	}

	/// Adds this type to the throws clause
	/// @param throwType the exception type
	/// @return this
	fn add_thrown_exception(&self, throw_type: &crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType) -> N {
		self.get_thrown_exceptions().add(throw_type);
		return self as N;
	}

	/// Adds this class to the throws clause
	/// @param clazz the exception class
	/// @return this
	fn add_thrown_exception(&self, clazz: &java::lang::Class) -> N {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_thrown_exception(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_class_or_interface_type(&clazz.getSimpleName()));
	}

	/// Check whether this elements throws this exception class.
	/// Note that this is simply a text compare of the simple name of the class,
	/// no actual type resolution takes place.
	/// @param clazz the class of the exception
	/// @return true if found in throws clause, false if not
	fn is_thrown(&self, clazz: &java::lang::Class) -> bool {
		return self.is_thrown(&clazz.getSimpleName());
	}

	/// Check whether this elements throws this exception class
	/// Note that this is simply a text compare,
	/// no actual type resolution takes place.
	/// @param throwableName the class of the exception
	/// @return true if found in throws clause, false if not
	fn is_thrown(&self, throwable_name: &java::lang::String) -> bool {
		return self.get_thrown_exceptions().stream().anyMatch(|t| t.to_string()?.equals(throwable_name));
	}
}