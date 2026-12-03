use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseClassOrInterfaceType;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;

/// A node that implements other types.
pub trait NodeWithImplements<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_implemented_types(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn get_implemented_types(&self, i: i32) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType {
		return self.get_implemented_types().get(i);
	}

	fn set_implemented_types(&self, implements_list: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class);

	fn set_implemented_type(&self, i: i32, implement: &crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> N {
		self.get_implemented_types().set(i, implement)?;
		return self as N;
	}

	fn add_implemented_type(&self, implement: &crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType) -> N {
		self.get_implemented_types().add(implement);
		return self as N;
	}

	/// @deprecated use addImplementedType instead
	fn add_implements(&self, name: &java::lang::String) -> N {
		return self.add_implemented_type(name);
	}

	/// @deprecated use addImplementedType instead
	fn add_implements(&self, clazz: &java::lang::Class) -> N {
		return self.add_implemented_type(clazz);
	}

	/// Add an implements to this
	/// @param name the name of the type to extends from
	/// @return this
	fn add_implemented_type(&self, name: &java::lang::String) -> N {
		self.get_implemented_types().add(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_class_or_interface_type(name));
		return self as N;
	}

	/// Add an implements to this and automatically add the import
	/// @param clazz the type to implements from
	/// @return this
	fn add_implemented_type(&self, clazz: &java::lang::Class) -> N {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_implemented_type(&clazz.getSimpleName());
	}
}