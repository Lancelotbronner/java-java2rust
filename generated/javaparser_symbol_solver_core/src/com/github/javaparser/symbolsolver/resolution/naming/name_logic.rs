use javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::package_declaration::PackageDeclaration;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::modules;
use javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
use javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::ast::stmt::try_stmt::TryStmt;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory;

/// NameLogic contains a set of static methods to implement the abstraction of a "Name" as defined
/// in Chapter 6 of the JLS. This code could be moved to an interface or base class in a successive version of
/// JavaParser.
pub struct NameLogic;

impl NameLogic {
	/// Is the given node a non-qualified name?
	/// @throws IllegalArgumentException if the node is not a name
	pub fn is_simple_name(node: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		return !crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_qualified_name(node)?;
	}

	/// Is the given node a qualified name?
	/// @throws IllegalArgumentException if the node is not a name
	pub fn is_qualified_name(node: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		if !crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_a_name(node) {
			return Err(IllegalArgumentException::new());
		}
		return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(node)?.contains(".");
	}

	/// Does the Node represent a Name?
	/// <p>
	/// Note that while most specific AST classes either always represent names or never represent names
	/// there are exceptions as the FieldAccessExpr
	pub fn is_a_name(node: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		if java::lang::instance_of::<FieldAccessExpr>(node) {
			let field_access_expr: FieldAccessExpr = node as FieldAccessExpr;
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_a_name(&field_access_expr.get_scope());
		}
		return java::lang::instance_of::<SimpleName>(node) || java::lang::instance_of::<Name>(node) || java::lang::instance_of::<ClassOrInterfaceType>(node) || java::lang::instance_of::<NameExpr>(node);
	}

	fn get_qualifier(node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::ast::node::Node {
		if java::lang::instance_of::<FieldAccessExpr>(node) {
			let field_access_expr: FieldAccessExpr = node as FieldAccessExpr;
			return field_access_expr.get_scope();
		}
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	fn get_right_most_name(node: &javaparser_core::com::github::javaparser::ast::node::Node) -> javaparser_core::com::github::javaparser::ast::node::Node {
		if java::lang::instance_of::<FieldAccessExpr>(node) {
			let field_access_expr: FieldAccessExpr = node as FieldAccessExpr;
			return field_access_expr.get_name();
		}
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	/// What is the Role of the given name? Does it represent a Declaration or a Reference?
	/// <p>
	/// This classification is purely syntactical, i.e., it does not require symbol resolution. For this reason in the
	/// future this could be moved to the core module of JavaParser.
	pub fn classify_role(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole {
		if !crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_a_name(name) {
			return Err(IllegalArgumentException::new("The given node is not a name"));
		}
		if !name.get_parent_node().isPresent() {
			return Err(IllegalArgumentException::new("We cannot understand the role of a name if it has no parent"));
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<Name>(), name, |p, c| p.get_qualifier().isPresent() && p.get_qualifier().get() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::classify_role(&name.get_parent_node().get())?;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<PackageDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ImportDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MarkerAnnotationExpr>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassOrInterfaceDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassOrInterfaceDeclaration>(), name, |p, c| p.get_extended_types().contains(c) || p.get_implemented_types().contains(c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassOrInterfaceType>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<FieldAccessExpr>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<Parameter>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodCallExpr>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ConstructorDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AnnotationDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AnnotationMemberDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AnnotationMemberDeclaration>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodDeclaration>(), name, |p, c| p.get_type() == c || p.get_thrown_exceptions().contains(c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<Parameter>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<Parameter>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TypePatternExpr>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TypePatternExpr>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ReceiverParameter>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodCallExpr>(), name, |p, c| p.get_name() == c || (p.get_type_arguments().isPresent() && p.get_type_arguments().get().contains(c)) || (p.has_scope() && p.get_scope().get() == c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ConstructorDeclaration>(), name, |p, c| p.get_name() == c || p.get_thrown_exceptions().contains(c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TypeParameter>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<EnumDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<EnumConstantDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<FieldAccessExpr>(), name, |p, c| p.get_name() == c || p.get_scope() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ObjectCreationExpr>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ReturnStmt>(), name, |p, c| p.get_expression().isPresent() && p.get_expression().get() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleDeclaration>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleRequiresDirective>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleExportsDirective>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleExportsDirective>(), name, |p, c| p.get_module_names().contains(c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleOpensDirective>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleOpensDirective>(), name, |p, c| p.get_module_names().contains(c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleUsesDirective>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleProvidesDirective>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassExpr>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ThisExpr>(), name, |p, c| p.get_type_name().isPresent() && p.get_type_name().get() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<SuperExpr>(), name, |p, c| p.get_type_name().isPresent() && p.get_type_name().get() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ArrayCreationExpr>(), name, |p, c| p.get_element_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<CastExpr>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<InstanceOfExpr>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TypeExpr>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ArrayAccessExpr>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<UnaryExpr>(), name, |p, c| p.get_expression() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AssignExpr>(), name, |p, c| p.get_target() == c || p.get_value() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TryStmt>(), name, |p, c| p.get_resources().contains(c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p, c| p.get_type() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p, c| p.get_initializer().isPresent() && p.get_initializer().get() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MemberValuePair>(), name, |p, c| p.get_value() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MemberValuePair>(), name, |p, c| p.get_name() == c) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Declaration;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ExplicitConstructorInvocationStmt>(), name, |p, c| (p.get_expression().isPresent() && p.get_expression().get() == c) || (p.get_type_arguments().isPresent() && p.get_type_arguments().get().contains(c))) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ObjectCreationExpr>(), name, |p, c| p.get_type() == c || (p.has_scope() && p.get_scope().get() == c)) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference;
		}
		if name.get_parent_node().isPresent() && NameLogic::is_a_name(&name.get_parent_node().get()) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::classify_role(&name.get_parent_node().get())?;
		}
		return Err(UnsupportedOperationException::new("Unable to classify role of name contained in " + name.get_parent_node().get().getClass().getSimpleName()));
	}

	pub fn classify_reference(name: &javaparser_core::com::github::javaparser::ast::node::Node, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory {
		if !name.get_parent_node().isPresent() {
			return Err(IllegalArgumentException::new("We cannot understand the category of a name if it has no parent"));
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::classify_role(name)? != crate::com::github::javaparser::symbolsolver::resolution::naming::name_role::NameRole::Reference {
			return Err(IllegalArgumentException::new("This method can be used only to classify names used as references"));
		}
		// JLS 6.5
		// First, context causes a name syntactically to fall into one of seven categories: ModuleName, PackageName,
		// TypeName, ExpressionName, MethodName, PackageOrTypeName, or AmbiguousName.
		let first: NameCategory = crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::syntactic_classification_according_to_context(name)?;
		if first.is_needing_disambiguation() {
			let second: NameCategory = crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::reclassification_of_contextually_ambiguous_names(name, first, type_solver)?;
			assert!(!second.is_needing_disambiguation());
			return second;
		}
		return first;
	}

	/// JLS 6.5.2. Reclassification of Contextually Ambiguous Names
	fn reclassification_of_contextually_ambiguous_names(name: &javaparser_core::com::github::javaparser::ast::node::Node, ambiguous_category: &crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory {
		if !ambiguous_category.is_needing_disambiguation() {
			return Err(IllegalArgumentException::new("The Name Category is not ambiguous: " + ambiguous_category));
		}
		if ambiguous_category == crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::AmbiguousName && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_simple_name(name)? {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::reclassification_of_contextually_ambiguous_simple_ambiguous_name(name, type_solver);
		}
		if ambiguous_category == crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::AmbiguousName && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_qualified_name(name)? {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::reclassification_of_contextually_ambiguous_qualified_ambiguous_name(name, type_solver)?;
		}
		if ambiguous_category == crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageOrTypeName {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::reclassification_of_contextually_ambiguous_package_or_type_name(name, type_solver)?;
		}
		return Err(UnsupportedOperationException::new("I do not know how to handle this semantic reclassification of ambiguous name categories"));
	}

	fn reclassification_of_contextually_ambiguous_package_or_type_name(name: &javaparser_core::com::github::javaparser::ast::node::Node, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory {
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_simple_name(name)? {
			if JavaParserFactory::get_context(name, type_solver)?.solve_type(&crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(name)?).is_solved() {
				return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName;
			}
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageName;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_qualified_name(name)? {
			if JavaParserFactory::get_context(name, type_solver)?.solve_type(&crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(name)?).is_solved() {
				return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName;
			}
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageName;
		}
		return Err(UnsupportedOperationException::new("This is unexpected: the name is neither simple or qualified"));
	}

	fn reclassification_of_contextually_ambiguous_qualified_ambiguous_name(name_node: &javaparser_core::com::github::javaparser::ast::node::Node, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory {
		// If the AmbiguousName is a qualified name, consisting of a name, a ".", and an Identifier, then the name to
		// the left of the "." is first reclassified, for it is itself an AmbiguousName. There is then a choice:
		let left_name: Node = NameLogic::get_qualifier(name_node)?;
		let right_name: String = NameLogic::name_as_string(&NameLogic::get_right_most_name(name_node)?)?;
		let left_name_category: NameCategory = crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::classify_reference(left_name, type_solver)?;
		if left_name_category == crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageName {
			if type_solver.has_type(&crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(name_node)?) {
				return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName;
			}
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageName;
		}
		if left_name_category == crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName {
			let scope_type_ref: SymbolReference<ResolvedTypeDeclaration> = JavaParserFactory::get_context(left_name, type_solver)?.solve_type(&NameLogic::name_as_string(left_name)?);
			if scope_type_ref.is_solved() {
				let scope_type: ResolvedTypeDeclaration = scope_type_ref.get_corresponding_declaration();
				if java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(scope_type) {
					let scope_ref_type: ResolvedReferenceTypeDeclaration = scope_type.as_reference_type()?;
					if scope_ref_type.get_all_methods().stream().anyMatch(|m| m.get_name().equals(right_name)) {
						return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
					}
					if scope_ref_type.get_all_fields().stream().anyMatch(|f| f.is_static() && f.get_name().equals(right_name)) {
						return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
					}
					if scope_ref_type.has_internal_type(right_name)? {
						return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName;
					}
					return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::CompilationError;
				}
				return Err(UnsupportedOperationException::new("The name is a type but it has been resolved to something that is not a reference type"));
			}
			return Err(UnsolvedSymbolException::new("Unable to solve context type: " + NameLogic::name_as_string(left_name)?));
		}
		if left_name_category == crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		return Err(UnsupportedOperationException::new("I do not know how to handle this semantic reclassification of ambiguous name categories"));
	}

	fn reclassification_of_contextually_ambiguous_simple_ambiguous_name(name_node: &javaparser_core::com::github::javaparser::ast::node::Node, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory {
		// If the AmbiguousName is a simple name, consisting of a single Identifier:
		//
		// * If the Identifier appears within the scope (§6.3) of a local variable declaration (§14.4) or parameter
		//   declaration (§8.4.1, §8.8.1, §14.20) or field declaration (§8.3) with that name, then the AmbiguousName is
		//   reclassified as an ExpressionName.
		let name: String = crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(name_node)?;
		let context: Context = JavaParserFactory::get_context(name_node, type_solver)?;
		if context.type_pattern_expr_in_scope(name).isPresent() {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		if context.local_variable_declaration_in_scope(name).isPresent() {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		if context.parameter_declaration_in_scope(name).isPresent() {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		if context.field_declaration_in_scope(name).isPresent() {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageName;
	}

	/// See JLS 6.5.1 Syntactic Classification of a Name According to Context.
	/// <p>
	/// Most users do not want to call directly this method but call classifyReference instead.
	pub fn syntactic_classification_according_to_context(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory {
		if name.get_parent_node().isPresent() {
			let parent: Node = name.get_parent_node().get();
			if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_a_name(parent) && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(name)?.equals(&crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(parent)?) {
				return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::syntactic_classification_according_to_context(parent)?;
			}
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_type_name(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_an_expression_name(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_method_name(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::MethodName;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_package_or_type_name(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageOrTypeName;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_ambiguous_name(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::AmbiguousName;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_module_name(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ModuleName;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_package_name(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::PackageName;
		}
		if java::lang::instance_of::<NameExpr>(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		if java::lang::instance_of::<FieldAccessExpr>(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		if java::lang::instance_of::<ClassOrInterfaceType>(name) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName;
		}
		if name.get_parent_node().isPresent() && java::lang::instance_of::<ClassOrInterfaceType>(name.get_parent_node().get()) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::TypeName;
		}
		if name.get_parent_node().isPresent() && java::lang::instance_of::<FieldAccessExpr>(name.get_parent_node().get()) {
			return crate::com::github::javaparser::symbolsolver::resolution::naming::name_category::NameCategory::ExpressionName;
		}
		return Err(UnsupportedOperationException::new("Unable to classify category of name contained in " + name.get_parent_node().get().getClass().getSimpleName() + ". See " + name + " at " + name.get_range()));
	}

	fn is_syntactically_a_ambiguous_name(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<FieldAccessExpr>(), name, |p, c| p.get_scope() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodCallExpr>(), name, |p, c| p.has_scope() && p.get_scope().get() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MemberValuePair>(), name, |p, c| p.get_value() == c) {
			return true;
		}
		// 6. To the left of :: in a method reference expression (§15.13)
		return false;
	}

	fn is_syntactically_a_package_or_type_name(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassOrInterfaceType>(), name, |p, c| p.get_scope().isPresent() && p.get_scope().get() == c && (crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_type_name(p) || crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_package_or_type_name(p))) {
			return true;
		}
		return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ImportDeclaration>(), name, |p, c| !p.is_static() && p.is_asterisk() && p.get_name() == name);
	}

	fn is_syntactically_a_method_name(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodCallExpr>(), name, |p, c| p.get_name() == c);
	}

	fn is_syntactically_a_module_name(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleRequiresDirective>(), name, |p, c| p.get_name() == name) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleExportsDirective>(), name, |p, c| p.get_module_names().contains(name)) {
			return true;
		}
		return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleOpensDirective>(), name, |p, c| p.get_module_names().contains(name));
	}

	fn is_syntactically_a_package_name(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		// 1. To the right of exports or opens in a module declaration
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleExportsDirective>(), name, |p, c| p.get_name() == name) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleOpensDirective>(), name, |p, c| p.get_name() == name) {
			return true;
		}
		// 2. To the left of the "." in a qualified PackageName
		return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<Name>(), name, |p, c| p.get_qualifier().isPresent() && p.get_qualifier().get() == name && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_syntactically_a_package_name(p));
	}

	fn is_syntactically_a_type_name(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleUsesDirective>(), name, |p, c| p.get_name() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ModuleProvidesDirective>(), name, |p, c| p.get_name() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ImportDeclaration>(), name, |p, c| !p.is_static() && !p.is_asterisk() && p.get_name() == name) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<Name>(), name, |larger_name, c| crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ImportDeclaration>(), larger_name, |import_decl, c2| import_decl.is_static() && !import_decl.is_asterisk() && import_decl.get_name() == c2)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ImportDeclaration>(), name, |import_decl, c2| import_decl.is_static() && !import_decl.is_asterisk() && import_decl.get_name() == c2) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ImportDeclaration>(), name, |p, c| p.is_static() && p.is_asterisk() && p.get_name() == name) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ConstructorDeclaration>(), name, |p, c| p.get_name() == name) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AnnotationExpr>(), name, |p, c| p.get_name() == name) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassExpr>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ThisExpr>(), name, |ne, c2| ne.get_type_name().isPresent() && ne.get_type_name().get() == c2) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<SuperExpr>(), name, |ne, c2| ne.get_type_name().isPresent() && ne.get_type_name().get() == c2) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassOrInterfaceDeclaration>(), name, |p, c| p.get_extended_types().contains(c) || p.get_implemented_types().contains(c)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodDeclaration>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AnnotationMemberDeclaration>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodDeclaration>(), name, |p, c| p.get_thrown_exceptions().contains(c)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ConstructorDeclaration>(), name, |p, c| p.get_thrown_exceptions().contains(c)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p1, c1| p1.get_type() == c1 && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<FieldDeclaration>(), p1, |p2, c2| p2.get_variables().contains(c2))) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<Parameter>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ReceiverParameter>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p1, c1| p1.get_type() == c1 && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarationExpr>(), p1, |p2, c2| p2.get_variables().contains(c2))) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ClassOrInterfaceType>(), name, |p, c| p.get_type_arguments().isPresent() && p.get_type_arguments().get().contains(c)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodCallExpr>(), name, |p, c| p.get_type_arguments().isPresent() && p.get_type_arguments().get().contains(c)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ObjectCreationExpr>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ArrayCreationExpr>(), name, |p, c| p.get_element_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<CastExpr>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<InstanceOfExpr>(), name, |p, c| p.get_type() == c) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TypeExpr>(), name, |p1, c1| p1.get_type() == c1 && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<MethodReferenceExpr>(), p1, |p2, c2| p2.get_scope() == c2)) {
			return true;
		}
		// wildcard type argument of a parameterized type, and classified as a TypeName.
		return false;
	}

	fn is_syntactically_an_expression_name(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> bool {
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |name_expr, c| name_expr.get_name() == c && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ExplicitConstructorInvocationStmt>(), name_expr, |ne, c2| ne.get_expression().isPresent() && ne.get_expression().get() == c2)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ExplicitConstructorInvocationStmt>(), name, |ne, c2| ne.get_expression().isPresent() && ne.get_expression().get() == c2) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |name_expr, c| name_expr.get_name() == c && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ObjectCreationExpr>(), name_expr, |ne, c2| ne.has_scope() && ne.get_scope().get() == c2)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ObjectCreationExpr>(), name, |ne, c2| ne.has_scope() && ne.get_scope().get() == c2) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |name_expr, c| name_expr.get_name() == c && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ArrayAccessExpr>(), name_expr, |ne, c2| ne.get_name() == c2)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<ArrayAccessExpr>(), name, |ne, c2| ne.get_name() == c2) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |name_expr, c| name_expr.get_name() == c && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<UnaryExpr>(), name_expr, |ne, c2| ne.get_expression() == c2 && ne.is_postfix())) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<UnaryExpr>(), name, |ne, c2| ne.get_expression() == c2 && ne.is_postfix()) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |name_expr, c| name_expr.get_name() == c && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AssignExpr>(), name_expr, |ne, c2| ne.get_target() == c2)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<AssignExpr>(), name, |ne, c2| ne.get_target() == c2) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |name_expr, c| name_expr.get_name() == c && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TryStmt>(), name_expr, |ne, c2| ne.get_resources().contains(c2))) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<NameExpr>(), name, |p1, /* NameExpr*/ 
		c1| p1.get_name() == c1 && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), p1, |p2, c2| p2.get_initializer().isPresent() && p2.get_initializer().get() == c2 && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarationExpr>(), p2, |p3, c3| p3.get_variables().contains(c3) && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TryStmt>(), p3, |p4, c4| p4.get_resources().contains(c4))))) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TryStmt>(), name, |ne, c2| ne.get_resources().contains(c2)) {
			return true;
		}
		if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarator>(), name, |p2, c2| p2.get_initializer().isPresent() && p2.get_initializer().get() == c2 && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<VariableDeclarationExpr>(), p2, |p3, c3| p3.get_variables().contains(c3) && crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(java::lang::class_of::<TryStmt>(), p3, |p4, c4| p4.get_resources().contains(c4)))) {
			return true;
		}
		return false;
	}

	/// Return the string representation of the name
	pub fn name_as_string(name: &javaparser_core::com::github::javaparser::ast::node::Node) -> java::lang::String {
		if !crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_a_name(name) {
			return Err(IllegalArgumentException::new("A name was expected"));
		}
		if java::lang::instance_of::<Name>(name) {
			return (name as Name).as_string();
		}
		if java::lang::instance_of::<SimpleName>(name) {
			return (name as SimpleName).get_identifier();
		}
		if java::lang::instance_of::<ClassOrInterfaceType>(name) {
			return (name as ClassOrInterfaceType).as_string();
		}
		if java::lang::instance_of::<FieldAccessExpr>(name) {
			let field_access_expr: FieldAccessExpr = name as FieldAccessExpr;
			if crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::is_a_name(&field_access_expr.get_scope()) {
				return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(&field_access_expr.get_scope())? + "." + crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::name_as_string(&field_access_expr.get_name())?;
			}
			return Err(IllegalArgumentException::new());
		}
		if java::lang::instance_of::<NameExpr>(name) {
			return (name as NameExpr).get_name_as_string();
		}
		return Err(UnsupportedOperationException::new("Unknown type of name found: " + name + " (" + name.getClass().getCanonicalName() + ")"));
	}

	fn when_parent_is<P, C>(parent_class: &java::lang::Class, child: C) -> bool {
		return crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::NameLogic::when_parent_is(parent_class, child, |p, c| true);
	}

	fn when_parent_is<P, C>(parent_class: &java::lang::Class, child: C, predicate: &crate::com::github::javaparser::symbolsolver::resolution::naming::name_logic::PredicateOnParentAndChild) -> bool {
		if child.get_parent_node().isPresent() {
			let parent: Node = child.get_parent_node().get();
			return parent_class.isInstance(parent) && predicate.is_satisfied(&parent_class.cast(parent), child);
		}
		return false;
	}
}

trait PredicateOnParentAndChild<P: javaparser_core::com::github::javaparser::ast::node::Node, C: javaparser_core::com::github::javaparser::ast::node::Node> {
	fn is_satisfied(&self, parent: P, child: C) -> bool;
}