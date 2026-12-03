use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use crate::com::github::javaparser::ast::expr::name_expr::NameExpr;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
use crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt;
use java::util::Optional;
use java::util::function::Predicate;

/// This class can be used to easily retrieve nodes from a JavaParser AST.
/// Note that methods with the prefix `demand` indicate that if the search value is not found, an exception will be thrown.
/// @author Federico Tomassetti
pub struct Navigator;

impl Navigator {
	fn new() -> crate::com::github::javaparser::resolution::navigator::Navigator {
		let mut self_ = Navigator;
	// prevent instantiation
		self_
	}

	pub fn demand_class(cu: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, qualified_name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration {
		let cd: ClassOrInterfaceDeclaration = crate::com::github::javaparser::resolution::navigator::Navigator::demand_class_or_interface(cu, qualified_name);
		if cd.is_interface() {
			return Err(IllegalStateException::new("Type is not a class"));
		}
		return cd;
	}

	pub fn demand_class_or_interface(compilation_unit: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, qualified_name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration {
		return crate::com::github::javaparser::resolution::navigator::Navigator::find_type(compilation_unit, qualified_name).map(|res| res.to_class_or_interface_declaration().orElseThrow(|| IllegalStateException::new("Type is not a class or an interface, it is " + res.getClass().getCanonicalName()))).orElseThrow(|| IllegalStateException::new("No type named '" + qualified_name + "'found"));
	}

	/// Returns the {@code (i+1)}'th constructor of the given type declaration, in textual order. The constructor that
	/// appears first has the index 0, the second one the index 1, and so on.
	/// @param td    The type declaration to search in. Note that only classes and enums have constructors.
	/// @param index The index of the desired constructor.
	/// @return The desired ConstructorDeclaration if it was found, else an exception is thrown.
	pub fn demand_constructor(td: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, index: i32) -> crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration {
		// TODO: Refactor to use `td.findAll(ConstructorDeclaration.class);` - potential difference re: searching only
		// immediate children?
		let mut found: ConstructorDeclaration = null;
		let mut i: i32 = 0;
		for bd in td.get_members() {
			if java::lang::instance_of::<ConstructorDeclaration>(bd) {
				let cd: ConstructorDeclaration = bd as ConstructorDeclaration;
				if i == index {
					found = cd;
					break;
				}
				i += 1;
			}
		}
		if found == null {
			return Err(IllegalStateException::new("No constructor with index " + index));
		}
		return found;
	}

	pub fn demand_enum(cu: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, qualified_name: &java::lang::String) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration {
		let res: Optional = crate::com::github::javaparser::resolution::navigator::Navigator::find_type(cu, qualified_name);
		if !res.isPresent() {
			return Err(IllegalStateException::new("No type found"));
		}
		if !(java::lang::instance_of::<EnumDeclaration>(res.get())) {
			return Err(IllegalStateException::new("Type is not an enum"));
		}
		return res.get() as EnumDeclaration;
	}

	pub fn demand_field(cd: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator {
		for bd in cd.get_members() {
			if java::lang::instance_of::<FieldDeclaration>(bd) {
				let fd: FieldDeclaration = bd as FieldDeclaration;
				for vd in fd.get_variables() {
					if vd.get_name().get_id().equals(name) {
						return vd;
					}
				}
			}
		}
		return Err(IllegalStateException::new("No field with given name"));
	}

	pub fn demand_interface(cu: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, qualified_name: &java::lang::String) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration {
		let cd: ClassOrInterfaceDeclaration = crate::com::github::javaparser::resolution::navigator::Navigator::demand_class_or_interface(cu, qualified_name);
		if !cd.is_interface() {
			return Err(IllegalStateException::new("Type is not an interface"));
		}
		return cd;
	}

	pub fn demand_method(cd: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, name: &java::lang::String) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		let mut found: MethodDeclaration = null;
		for bd in cd.get_members() {
			if java::lang::instance_of::<MethodDeclaration>(bd) {
				let md: MethodDeclaration = bd as MethodDeclaration;
				if md.get_name_as_string().equals(name) {
					if found != null {
						return Err(IllegalStateException::new("Ambiguous getName"));
					}
					found = md;
				}
			}
		}
		if found == null {
			return Err(IllegalStateException::new("No method called " + name));
		}
		return found;
	}

	pub fn demand_node_of_given_class<N>(node: &crate::com::github::javaparser::ast::node::Node, clazz: &java::lang::Class) -> N {
		return node.find_first(clazz)?.orElseThrow(IllegalArgumentException::new);
	}

	pub fn demand_parent_node(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
		return node.get_parent_node().orElseThrow(|| IllegalStateException::new("Parent not found, the node does not appear to be inserted in a correct AST"));
	}

	/// Traverses the parent chain starting at {@code node} and returns the
	/// first Node that returns make {@code isAcceptedParentNode} evaluate to
	/// {@code true}.
	pub fn demand_parent_node(node: &crate::com::github::javaparser::ast::node::Node, is_accepted_parent_node: &java::util::function::Predicate) -> crate::com::github::javaparser::ast::node::Node {
		let mut parent: Node = node;
		loop {
			parent = crate::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(parent);
			if !(!is_accepted_parent_node.test(parent)) {
				break;
			}
		}
		return parent;
	}

	pub fn demand_return_stmt(method: &crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt {
		return crate::com::github::javaparser::resolution::navigator::Navigator::demand_node_of_given_class(method, java::lang::class_of::<ReturnStmt>())?;
	}

	pub fn demand_switch(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt {
		return crate::com::github::javaparser::resolution::navigator::Navigator::find_switch_helper(node).orElseThrow(IllegalArgumentException::new);
	}

	pub fn demand_variable_declaration(node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String) -> java::util::Optional {
		return node.find_first(java::lang::class_of::<VariableDeclarator>(), |n| n.get_name_as_string().equals(name))?;
	}

	pub fn find_method_call(node: &crate::com::github::javaparser::ast::node::Node, method_name: &java::lang::String) -> java::util::Optional {
		return node.find_first(java::lang::class_of::<MethodCallExpr>(), |n| n.get_name_as_string().equals(method_name))?;
	}

	pub fn find_name_expression(node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String) -> java::util::Optional {
		return node.find_first(java::lang::class_of::<NameExpr>(), |n| n.get_name_as_string().equals(name))?;
	}

	/// @deprecated Use {@link #demandNodeOfGivenClass(Node, Class)}
	pub fn find_node_of_given_class<N>(node: &crate::com::github::javaparser::ast::node::Node, clazz: &java::lang::Class) -> N {
		return crate::com::github::javaparser::resolution::navigator::Navigator::demand_node_of_given_class(node, clazz)?;
	}

	/// @deprecated Use {@link #demandReturnStmt(MethodDeclaration)}
	pub fn find_return_stmt(method: &crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration) -> crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt {
		return crate::com::github::javaparser::resolution::navigator::Navigator::demand_return_stmt(method)?;
	}

	pub fn find_simple_name(node: &crate::com::github::javaparser::ast::node::Node, name: &java::lang::String) -> java::util::Optional {
		return node.find_first(java::lang::class_of::<SimpleName>(), |n| n.as_string().equals(name))?;
	}

	/// @deprecated Use {@link #demandSwitch(Node)}
	pub fn find_switch(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt {
		return crate::com::github::javaparser::resolution::navigator::Navigator::demand_switch(node);
	}

	fn find_switch_helper(node: &crate::com::github::javaparser::ast::node::Node) -> java::util::Optional {
		if java::lang::instance_of::<SwitchStmt>(node) {
			return Optional::of(node as SwitchStmt);
		}
		return node.find_first(java::lang::class_of::<SwitchStmt>())?;
	}

	/// Looks among the type declared in the Compilation Unit for one having the specified name.
	/// The name can be qualified with respect to the compilation unit. For example, if the compilation
	/// unit is in package a.b; and it contains two top level classes named C and D, with class E being defined inside D
	/// then the qualifiedName that can be resolved are "C", "D", and "D.E".
	pub fn find_type(cu: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, qualified_name: &java::lang::String) -> java::util::Optional {
		if cu.get_types().is_empty() {
			return Optional::empty();
		}
		/* final */ let type_name: String = crate::com::github::javaparser::resolution::navigator::Navigator::get_outer_type_name(qualified_name);
		let r#type: Optional = cu.get_types().stream().filter(|t| t.get_name().get_id().equals(type_name)).findFirst();
		/* final */ let inner_type_name: String = crate::com::github::javaparser::resolution::navigator::Navigator::get_inner_type_name(qualified_name);
		if r#type.isPresent() && !inner_type_name.isEmpty() {
			return crate::com::github::javaparser::resolution::navigator::Navigator::find_type(&r#type.get(), inner_type_name);
		}
		return r#type;
	}

	/// Looks among the type declared in the TypeDeclaration for one having the specified name.
	/// The name can be qualified with respect to the TypeDeclaration. For example, if the class declaration defines
	/// class D and class D contains an internal class named E then the qualifiedName that can be resolved are "D", and
	/// "D.E".
	pub fn find_type(td: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, qualified_name: &java::lang::String) -> java::util::Optional {
		/* final */ let type_name: String = crate::com::github::javaparser::resolution::navigator::Navigator::get_outer_type_name(qualified_name);
		let mut r#type: Optional = Optional::empty();
		for n in td.get_members() {
			if java::lang::instance_of::<TypeDeclaration>(n) && (n as TypeDeclaration<?>).get_name().get_id().equals(type_name) {
				r#type = Optional::of(n as TypeDeclaration<?>);
				break;
			}
		}
		/* final */ let inner_type_name: String = crate::com::github::javaparser::resolution::navigator::Navigator::get_inner_type_name(qualified_name);
		if r#type.isPresent() && !inner_type_name.isEmpty() {
			return crate::com::github::javaparser::resolution::navigator::Navigator::find_type(&r#type.get(), inner_type_name);
		}
		return r#type;
	}

	fn get_inner_type_name(qualified_name: &java::lang::String) -> java::lang::String {
		if qualified_name.contains(".") {
			return qualified_name.split("\\.", 2)[1];
		}
		return "";
	}

	fn get_outer_type_name(qualified_name: &java::lang::String) -> java::lang::String {
		return qualified_name.split("\\.", 2)[0];
	}

	/// @deprecated Use {@link #demandParentNode(Node)}
	pub fn require_parent_node(node: &crate::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::ast::node::Node {
		return crate::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node);
	}
}