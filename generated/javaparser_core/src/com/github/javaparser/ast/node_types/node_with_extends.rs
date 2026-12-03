use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseClassOrInterfaceType;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;

/// A node that explicitly extends other types, using the {@code extends} keyword.
pub trait NodeWithExtends<N: crate::com::github::javaparser::ast::node::Node> {
	/// @return All extended types that have been explicitly added (thus exist within the AST).
	/// Note that this can contain more than one item if this is an interface.
	/// Note that this will not include {@code java.lang.Object} unless it is explicitly added (e.g. {@code class X extends Object {}})
	/// If you want the implicitly extended types, you will need a resolved reference.
	fn get_extended_types(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class);

	fn get_extended_types(&self, i: i32) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType {
		return self.get_extended_types().get(i);
	}

	fn set_extended_types(&self, extends_list: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn set_extended_type(&self, i: i32, extend: &crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> N {
		self.get_extended_types().set(i, extend)?;
		return self as N;
	}

	fn add_extended_type(&self, extend: &crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> N {
		self.get_extended_types().add(extend);
		return self as N;
	}

	/// @deprecated use addExtendedType
	fn add_extends(&self, clazz: &java::lang::Class) -> N {
		return self.add_extended_type(clazz);
	}

	/// @deprecated use addExtendedType
	fn add_extends(&self, name: &java::lang::String) -> N {
		return self.add_extended_type(name);
	}

	/// Add an "extends" to this and automatically add the import
	/// @param clazz the class to extend from
	/// @return this
	fn add_extended_type(&self, clazz: &java::lang::Class) -> N {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_extended_type(&clazz.getSimpleName());
	}

	/// Add an "extends" to this
	/// @param name the name of the type to extends from
	/// @return this
	fn add_extended_type(&self, name: &java::lang::String) -> N {
		self.get_extended_types().add(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_class_or_interface_type(name));
		return self as N;
	}
}