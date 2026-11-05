use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseType;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use java::util::Arrays;
use java::util::Optional;
use java::util::stream::Stream;

pub trait NodeWithParameters<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_parameters(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn get_parameter(&self, i: i32) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		return self.get_parameters().get(i);
	}

	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class);

	fn set_parameter(&self, i: i32, parameter: &crate::com::github::javaparser::ast::body::parameter::Parameter) -> N {
		self.get_parameters().set(i, parameter)?;
		return self as N;
	}

	fn set_parameters(&self, parameters: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn add_parameter(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String) -> N {
		return self.add_parameter(Parameter::new(r#type, name));
	}

	fn add_parameter(&self, param_class: &java::lang::Class, name: &java::lang::String) -> N {
		self.try_add_import_to_parent_compilation_unit(param_class);
		return self.add_parameter(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(&param_class.getSimpleName()), name);
	}

	/// Remember to import the class in the compilation unit yourself
	/// @param className the name of the class, ex : org.test.Foo or Foo if you added manually the import
	/// @param name      the name of the parameter
	fn add_parameter(&self, class_name: &java::lang::String, name: &java::lang::String) -> N {
		return self.add_parameter(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(class_name), name);
	}

	fn add_parameter(&self, parameter: &crate::com::github::javaparser::ast::body::parameter::Parameter) -> N {
		self.get_parameters().add(parameter);
		return self as N;
	}

	fn add_and_get_parameter(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		return self.add_and_get_parameter(Parameter::new(r#type, name));
	}

	fn add_and_get_parameter(&self, param_class: &java::lang::Class, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		self.try_add_import_to_parent_compilation_unit(param_class);
		return self.add_and_get_parameter(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(&param_class.getSimpleName()), name);
	}

	/// Remember to import the class in the compilation unit yourself
	/// @param className the name of the class, ex : org.test.Foo or Foo if you added manually the import
	/// @param name      the name of the parameter
	/// @return the {@link Parameter} created
	fn add_and_get_parameter(&self, class_name: &java::lang::String, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		return self.add_and_get_parameter(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(class_name), name);
	}

	fn add_and_get_parameter(&self, parameter: &crate::com::github::javaparser::ast::body::parameter::Parameter) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		self.get_parameters().add(parameter);
		return parameter;
	}

	/// Try to find a {@link Parameter} by its name
	/// @param name the name of the param
	/// @return null if not found, the param found otherwise
	fn get_parameter_by_name(&self, name: &java::lang::String) -> java::util::Optional {
		return self.get_parameters().stream().filter(|p| p.get_name_as_string().equals(name)).findFirst();
	}

	/// Try to find a {@link Parameter} by its type
	/// @param type the type of the param
	/// @return null if not found, the param found otherwise
	fn get_parameter_by_type(&self, r#type: &java::lang::String) -> java::util::Optional {
		return self.get_parameters().stream().filter(|p| p.get_type().to_string()?.equals(r#type)).findFirst();
	}

	/// Try to find a {@link Parameter} by its type
	/// @param type the type of the param <b>take care about generics, it wont work</b>
	/// @return null if not found, the param found otherwise
	fn get_parameter_by_type(&self, r#type: &java::lang::Class) -> java::util::Optional {
		return self.get_parameters().stream().filter(|p| p.get_type().to_string()?.equals(&r#type.getSimpleName())).findFirst();
	}

	/// Check if the parameters have certain types. The given parameter types must <i>literally</i> match the declared
	/// types of this node's parameters, so passing the string {@code "List"} to this method will be considered a match
	/// if this node has exactly one parameter whose type is declared as {@code List}, but not if the parameter type is
	/// declared as {@code java.util.List} or {@code java.awt.List}. Conversely, passing the string
	/// {@code "java.util.List"} to this method will be considered a match if this node has exactly one parameter whose
	/// type is declared as {@code java.util.List}, but not if the parameter type is declared as {@code List}. Similarly,
	/// note that generics are matched as well: If this node has one parameter declared as {@code List&lt;String&gt;},
	/// then it will be considered as a match only if the given string is {@code "List&lt;String&gt;"}, but not if the
	/// given string is only {@code "List"}.
	/// @param paramTypes the types of parameters like {@code "Map&lt;Integer,String&gt;", "int"} to match
	/// {@code void foo(Map&lt;Integer,String&gt; myMap, int number)}.
	/// @return {@code true} if all parameters match one by one, in the given order.
	fn has_parameters_of_type(&self, param_types: &[java::lang::String]) -> bool {
		return self.get_parameters().stream().map(|p| p.get_type().as_string()).collect(&java::util::stream::Collectors::toList()).equals(&Arrays::asList(param_types));
	}

	/// Check if the parameters have certain types. Note that this is a match in SimpleName, so {@code java.awt.List} and
	/// {@code java.util.List} are identical to this algorithm. In addition, note that it is the erasure of each type
	/// which is considered, so passing {@code List.class} to this method will be considered a match if this node has
	/// exactly one parameter whose type is named {@code List}, regardless of whether the parameter type is declared
	/// without generics as {@code List}, or with generics as {@code List&lt;String&gt;}, or {@code List&lt;Integer&gt;},
	/// etc.
	/// @param paramTypes the types of parameters like {@code Map.class, int.class} to match
	/// {@code void foo(Map&lt;Integer,String&gt; myMap, int number)}.
	/// @return {@code true} if all parameters match one by one, in the given order.
	fn has_parameters_of_type(&self, param_types: &[java::lang::Class]) -> bool {
		return // is "List<String>", we want to consider it as "List", so we need to call getName()
		self.get_parameters().stream().map(|p| p.get_type().to_class_or_interface_type().map(NodeWithSimpleName::getNameAsString).orElseGet(|| p.get_type().as_string())).collect(&java::util::stream::Collectors::toList()).equals(&Stream::of(param_types).map(Class::getSimpleName).collect(&java::util::stream::Collectors::toList()));
	}
}