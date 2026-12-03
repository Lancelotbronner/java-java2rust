use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseType;
use crate::com::github::javaparser::utils::utils::Utils::assertNonEmpty;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::r#type::r#type::Type;

/// A node with a type.
/// <p>
/// The main reason for this interface is to permit users to manipulate homogeneously all nodes with getType/setType
/// methods
/// @since 2.3.1
pub trait NodeWithType<N: crate::com::github::javaparser::ast::node::Node, T: crate::com::github::javaparser::ast::r#type::r#type::Type> {
	/// Gets the type
	/// @return the type
	fn get_type(&self) -> T;

	/// Sets the type
	/// @param type the type
	/// @return this
	fn set_type(&self, r#type: T) -> N;

	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class);

	/// Sets this type to this class and try to import it to the {@link CompilationUnit} if needed
	/// @param typeClass the type
	/// @return this
	fn set_type(&self, type_class: &java::lang::Class) -> N {
		self.try_add_import_to_parent_compilation_unit(type_class);
		return self.set_type(crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(&type_class.getSimpleName()) as T);
	}

	fn set_type(&self, type_string: &java::lang::String) -> N {
		crate::com::github::javaparser::utils::utils::Utils::assert_non_empty(type_string)?;
		return self.set_type(crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(type_string) as T);
	}

	fn get_type_as_string(&self) -> java::lang::String {
		return self.get_type().as_string();
	}
}