use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseType;
use crate::com::github::javaparser::ast::modifier::Modifier::Keyword;
use crate::com::github::javaparser::ast::modifier::Keyword::*;
use crate::com::github::javaparser::ast::modifier::Modifier::createModifierList;
use java::util::Collections::unmodifiableList;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::ast::r#type::void_type::VoidType;
use java::util::List;
use java::util::Optional;

/// A node having members.
/// <p>
/// The main reason for this interface is to permit users to manipulate homogeneously all nodes with a getMembers
/// method.
pub trait NodeWithMembers: crate::com::github::javaparser::ast::node_types::node_with_simple_name::NodeWithSimpleName<N: crate::com::github::javaparser::ast::node::Node> {
	/// @return all members inside the braces of this node,
	/// like fields, methods, nested types, etc.
	fn get_members(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class);

	fn get_member(&self, i: i32) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
		return self.get_members().get(i);
	}

	fn set_member(&self, i: i32, member: &crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration) -> N {
		self.get_members().set(i, member)?;
		return self as N;
	}

	fn add_member(&self, member: &crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration) -> N {
		self.get_members().add(member);
		return self as N;
	}

	fn set_members(&self, members: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	/// Add a field to this and automatically add the import of the type if needed
	/// @param typeClass the type of the field
	/// @param name      the name of the field
	/// @param modifiers the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the {@link FieldDeclaration} created
	fn add_field(&self, type_class: &java::lang::Class, name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		self.try_add_import_to_parent_compilation_unit(type_class);
		return self.add_field(&type_class.getSimpleName(), name, modifiers);
	}

	/// Add a field to this.
	/// @param type      the type of the field
	/// @param name      the name of the field
	/// @param modifiers the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the {@link FieldDeclaration} created
	fn add_field(&self, r#type: &java::lang::String, name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(r#type), name, modifiers);
	}

	/// Add a field to this.
	/// @param type      the type of the field
	/// @param name      the name of the field
	/// @param modifiers the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the {@link FieldDeclaration} created
	fn add_field(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let field_declaration: FieldDeclaration = FieldDeclaration::new();
		let variable: VariableDeclarator = VariableDeclarator::new(r#type, name);
		field_declaration.get_variables().add(variable);
		field_declaration.set_modifiers(&crate::com::github::javaparser::ast::modifier::Modifier::create_modifier_list(modifiers))?;
		self.get_members().add(field_declaration);
		return field_declaration;
	}

	/// Add a field to this and automatically add the import of the type if needed
	/// @param typeClass   the type of the field
	/// @param name        the name of the field
	/// @param initializer the initializer of the field
	/// @param modifiers   the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the {@link FieldDeclaration} created
	fn add_field_with_initializer(&self, type_class: &java::lang::Class, name: &java::lang::String, initializer: &crate::com::github::javaparser::ast::expr::expression::Expression, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		self.try_add_import_to_parent_compilation_unit(type_class);
		return self.add_field_with_initializer(&type_class.getSimpleName(), name, initializer, modifiers);
	}

	/// Add a field to this.
	/// @param type        the type of the field
	/// @param name        the name of the field
	/// @param initializer the initializer of the field
	/// @param modifiers   the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the {@link FieldDeclaration} created
	fn add_field_with_initializer(&self, r#type: &java::lang::String, name: &java::lang::String, initializer: &crate::com::github::javaparser::ast::expr::expression::Expression, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field_with_initializer(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type(r#type), name, initializer, modifiers);
	}

	/// Add a field to this.
	/// @param type        the type of the field
	/// @param name        the name of the field
	/// @param initializer the initializer of the field
	/// @param modifiers   the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the {@link FieldDeclaration} created
	fn add_field_with_initializer(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String, initializer: &crate::com::github::javaparser::ast::expr::expression::Expression, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let declaration: FieldDeclaration = self.add_field(r#type, name, modifiers);
		declaration.get_variables().iterator().next().set_initializer(initializer);
		return declaration;
	}

	/// Add a private field to this.
	/// @param typeClass the type of the field
	/// @param name      the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_private_field(&self, type_class: &java::lang::Class, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(type_class, name, Keyword::Private);
	}

	/// Add a private field to this and automatically add the import of the type if
	/// needed.
	/// @param type the type of the field
	/// @param name the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_private_field(&self, r#type: &java::lang::String, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(r#type, name, Keyword::Private);
	}

	/// Add a private field to this.
	/// @param type the type of the field
	/// @param name the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_private_field(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(r#type, name, Keyword::Private);
	}

	/// Add a public field to this.
	/// @param typeClass the type of the field
	/// @param name      the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_public_field(&self, type_class: &java::lang::Class, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(type_class, name, Keyword::Public);
	}

	/// Add a public field to this and automatically add the import of the type if
	/// needed.
	/// @param type the type of the field
	/// @param name the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_public_field(&self, r#type: &java::lang::String, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(r#type, name, Keyword::Public);
	}

	/// Add a public field to this.
	/// @param type the type of the field
	/// @param name the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_public_field(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(r#type, name, Keyword::Public);
	}

	/// Add a protected field to this.
	/// @param typeClass the type of the field
	/// @param name      the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_protected_field(&self, type_class: &java::lang::Class, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(type_class, name, Keyword::Protected);
	}

	/// Add a protected field to this and automatically add the import of the type
	/// if needed.
	/// @param type the type of the field
	/// @param name the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_protected_field(&self, r#type: &java::lang::String, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(r#type, name, Keyword::Protected);
	}

	/// Add a protected field to this.
	/// @param type the type of the field
	/// @param name the name of the field
	/// @return the {@link FieldDeclaration} created
	fn add_protected_field(&self, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.add_field(r#type, name, Keyword::Protected);
	}

	/// Adds a methods with void return by default to this.
	/// @param methodName the method name
	/// @param modifiers  the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the {@link MethodDeclaration} created
	fn add_method(&self, method_name: &java::lang::String, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		let method_declaration: MethodDeclaration = MethodDeclaration::new();
		method_declaration.set_name(method_name)?;
		method_declaration.set_type(VoidType::new())?;
		method_declaration.set_modifiers(&crate::com::github::javaparser::ast::modifier::Modifier::create_modifier_list(modifiers))?;
		self.get_members().add(method_declaration);
		return method_declaration;
	}

	/// Adds a constructor to this node with members.
	/// @param modifiers the modifiers like {@link Modifier.Keyword#PUBLIC}
	/// @return the created constructor
	fn add_constructor(&self, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration {
		let constructor_declaration: ConstructorDeclaration = ConstructorDeclaration::new();
		constructor_declaration.set_modifiers(&crate::com::github::javaparser::ast::modifier::Modifier::create_modifier_list(modifiers))?;
		constructor_declaration.set_name(&self.get_name())?;
		self.get_members().add(constructor_declaration);
		return constructor_declaration;
	}

	/// Add an initializer block ({@link InitializerDeclaration}) to this.
	fn add_initializer(&self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		let block: BlockStmt = BlockStmt::new();
		let initializer_declaration: InitializerDeclaration = InitializerDeclaration::new(false, block);
		self.get_members().add(initializer_declaration);
		return block;
	}

	/// Add a static initializer block ({@link InitializerDeclaration}) to this.
	fn add_static_initializer(&self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		let block: BlockStmt = BlockStmt::new();
		let initializer_declaration: InitializerDeclaration = InitializerDeclaration::new(true, block);
		self.get_members().add(initializer_declaration);
		return block;
	}

	/// Try to find a {@link MethodDeclaration} by its name
	/// @param name the name of the method
	/// @return the methods found (multiple in case of overloading)
	fn get_methods_by_name(&self, name: &java::lang::String) -> java::util::List {
		return java::util::Collections::unmodifiableList(&self.get_methods().stream().filter(|m| m.get_name_as_string().equals(name)).collect(&java::util::stream::Collectors::toList()));
	}

	/// Find all methods in the members of this node.
	/// @return the methods found. This list is immutable.
	fn get_methods(&self) -> java::util::List {
		return java::util::Collections::unmodifiableList(&self.get_members().stream().filter(|m| java::lang::instance_of::<MethodDeclaration>(m)).map(|m| m as MethodDeclaration).collect(&java::util::stream::Collectors::toList()));
	}

	/// Try to find a {@link MethodDeclaration} by its parameter types. The given parameter types must <i>literally</i>
	/// match the declared types of this node's parameters, so passing the string {@code "List"} to this method will find
	/// all methods that have exactly one parameter whose type is declared as {@code List}, but not methods with exactly
	/// one parameter whose type is declared as {@code java.util.List} or {@code java.awt.List}. Conversely, passing the
	/// string {@code "java.util.List"} to this method will find all methods that have exactly one parameter whose type
	/// is declared as {@code java.util.List}, but not if the parameter type is declared as {@code List}. Similarly,
	/// note that generics are matched as well: If there is a method that has a parameter declared as
	/// {@code List&lt;String&gt;}, then it will be considered as a match only if the given string is
	/// {@code "List&lt;String&gt;"}, but not if the given string is only {@code "List"}.
	/// @param paramTypes the types of parameters like {@code "Map&lt;Integer, String&gt;", "int"} to match
	/// {@code void foo(Map&lt;Integer,String&gt; myMap, int number)}
	/// @return the methods found
	fn get_methods_by_parameter_types(&self, param_types: &[java::lang::String]) -> java::util::List {
		return java::util::Collections::unmodifiableList(&self.get_methods().stream().filter(|m| m.has_parameters_of_type(param_types)).collect(&java::util::stream::Collectors::toList()));
	}

	/// Try to find {@link MethodDeclaration}s by their name and parameter types. Parameter types are matched exactly as
	/// in the case of {@link #getMethodsByParameterTypes(String...)}.
	/// @param paramTypes the types of parameters like {@code "Map&lt;Integer, String&gt;", "int"} to match
	/// {@code void foo(Map&lt;Integer,String&gt; myMap, int number)}
	/// @return the methods found
	fn get_methods_by_signature(&self, name: &java::lang::String, param_types: &[java::lang::String]) -> java::util::List {
		return java::util::Collections::unmodifiableList(&self.get_methods_by_name(name).stream().filter(|m| m.has_parameters_of_type(param_types)).collect(&java::util::stream::Collectors::toList()));
	}

	/// Try to find a {@link MethodDeclaration} by its parameter types. Note that this is a match in SimpleName, so
	/// {@code java.awt.List} and {@code java.util.List} are identical to this algorithm. In addition, note that it is
	/// the erasure of each type which is considered, so passing {@code List.class} to this method will return all
	/// methods that have exactly one parameter whose type is named {@code List}, regardless of whether the parameter
	/// type is declared without generics as {@code List}, or with generics as {@code List&lt;String&gt;}, or
	/// {@code List&lt;Integer&gt;}, etc.
	/// @param paramTypes the types of parameters like {@code Map.class, int.class} to match
	/// {@code void foo(Map&lt;Integer,String&gt; myMap, int number)}
	/// @return the methods found
	fn get_methods_by_parameter_types(&self, param_types: &[java::lang::Class]) -> java::util::List {
		return java::util::Collections::unmodifiableList(&self.get_methods().stream().filter(|m| m.has_parameters_of_type(param_types)).collect(&java::util::stream::Collectors::toList()));
	}

	/// Find all constructors in the members of this node.
	/// Note that only "normal" constructors, not the "compact" constructors", within {@link RecordDeclaration}
	/// are included in the output of this method.
	/// @return the constructors found. This list is immutable.
	fn get_constructors(&self) -> java::util::List {
		return java::util::Collections::unmodifiableList(&self.get_members().stream().filter(|m| java::lang::instance_of::<ConstructorDeclaration>(m)).map(|m| m as ConstructorDeclaration).collect(&java::util::stream::Collectors::toList()));
	}

	/// Try to find a {@link ConstructorDeclaration} with no parameters.
	/// @return the constructor found, if any.
	fn get_default_constructor(&self) -> java::util::Optional {
		return self.get_members().stream().filter(|m| java::lang::instance_of::<ConstructorDeclaration>(m)).map(|m| m as ConstructorDeclaration).filter(|cd| cd.get_parameters().is_empty()).findFirst();
	}

	/// Try to find a {@link ConstructorDeclaration} by its parameter types. The given parameter types must
	/// <i>literally</i> match the declared types of the desired constructor, so passing the string {@code "List"} to
	/// this method will search for a constructor that has exactly one parameter whose type is declared as {@code List},
	/// but not for a constructor with exactly one parameter whose type is declared as {@code java.util.List} or
	/// {@code java.awt.List}. Conversely, passing the string {@code "java.util.List"} to this method will search for a
	/// constructor that has exactly one parameter whose type is declared as {@code java.util.List}, but not for a
	/// constructor whose type is declared as {@code List}. Similarly, note that generics are matched as well: If there
	/// is a constructor that has a parameter declared as {@code List&lt;String&gt;}, then it will be considered as a
	/// match only if the given string is {@code "List&lt;String&gt;"}, but not if the given string is only
	/// {@code "List"}.
	/// @param paramTypes the types of parameters like {@code "Map&lt;Integer, String&gt;", "int"} to match
	/// {@code Foo(Map&lt;Integer,String&gt; myMap, int number)}
	/// @return the constructor found, if any.
	fn get_constructor_by_parameter_types(&self, param_types: &[java::lang::String]) -> java::util::Optional {
		return self.get_constructors().stream().filter(|m| m.has_parameters_of_type(param_types)).findFirst();
	}

	/// Try to find a {@link ConstructorDeclaration} by its parameter types.  Note that this is a match in SimpleName,
	/// so {@code java.awt.List} and {@code java.util.List} are identical to this algorithm. In addition, note that it is
	/// the erasure of each type which is considered, so passing {@code List.class} to this method will search for a
	/// constructor that has exactly one parameter whose type is named {@code List}, regardless of whether the parameter
	/// type is declared without generics as {@code List}, or with generics as {@code List&lt;String&gt;}, or
	/// {@code List&lt;Integer&gt;}, etc.
	/// @param paramTypes the types of parameters like {@code Map.class, int.class} to match
	/// {@code Foo(Map&lt;Integer,String&gt; myMap, int number)}
	/// @return the constructor found, if any.
	fn get_constructor_by_parameter_types(&self, param_types: &[java::lang::Class]) -> java::util::Optional {
		return self.get_constructors().stream().filter(|m| m.has_parameters_of_type(param_types)).findFirst();
	}

	/// Try to find a {@link FieldDeclaration} by its name
	/// @param name the name of the field
	/// @return null if not found, the FieldDeclaration otherwise
	fn get_field_by_name(&self, name: &java::lang::String) -> java::util::Optional {
		return self.get_members().stream().filter(|m| java::lang::instance_of::<FieldDeclaration>(m)).map(|f| f as FieldDeclaration).filter(|f| f.get_variables().stream().anyMatch(|var| var.get_name_as_string().equals(name))).findFirst();
	}

	/// Find all fields in the members of this node.
	/// @return the fields found. This list is immutable.
	fn get_fields(&self) -> java::util::List {
		return java::util::Collections::unmodifiableList(&self.get_members().stream().filter(|m| java::lang::instance_of::<FieldDeclaration>(m)).map(|m| m as FieldDeclaration).collect(&java::util::stream::Collectors::toList()));
	}

	/// @return true if there are no members contained in this node.
	fn is_empty(&self) -> bool {
		return self.get_members().is_empty();
	}
}