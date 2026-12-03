use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use javaparser_core::com::github::javaparser::ast::modifier::Modifier;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct JavaParserFieldDeclaration {
	variable_declarator: javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator,
	wrapped_node: javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl JavaParserFieldDeclaration {
	pub fn new(variable_declarator: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.IllegalArgumentException | java.lang.IllegalStateException) */ -> crate::com::github::javaparser::symbolsolver::javaparsermodel::declarations::java_parser_field_declaration::JavaParserFieldDeclaration {
		let mut self_ = JavaParserFieldDeclaration {
			variable_declarator: null,
			wrapped_node: null,
			type_solver: null,
		};

		if type_solver == null {
			return Err(IllegalArgumentException::new("typeSolver should not be null"));
		}
		self_.variableDeclarator = variable_declarator;
		self_.typeSolver = type_solver;
		if !(java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(variable_declarator))) {
			return Err(IllegalStateException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(variable_declarator).getClass().getCanonicalName()));
		}
		self_.wrappedNode = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(variable_declarator) as FieldDeclaration;
		self_
	}

	pub fn get_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return JavaParserFacade::get(self.type_solver).convert(&self.variable_declarator.get_type(), self.wrapped_node);
	}

	pub fn get_name(&self) -> java::lang::String {
		return self.variable_declarator.get_name().get_id();
	}

	pub fn is_static(&self) -> bool {
		return self.wrapped_node.has_modifier(javaparser_core::com::github::javaparser::ast::modifier::Keyword::Static);
	}

	pub fn is_volatile(&self) -> bool {
		return self.wrapped_node.has_modifier(javaparser_core::com::github::javaparser::ast::modifier::Keyword::Volatile);
	}

	pub fn is_field(&self) -> bool {
		return true;
	}

	/// Returns the JavaParser node associated with this JavaParserFieldDeclaration.
	/// @return A visitable JavaParser node wrapped by this object.
	pub fn get_wrapped_node(&self) -> javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		return self.wrapped_node;
	}

	pub fn get_variable_declarator(&self) -> javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator {
		return self.variable_declarator;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "JavaParserFieldDeclaration{" + self.get_name() + "}";
	}

	pub fn access_specifier(&self) -> javaparser_core::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		return self.wrapped_node.get_access_specifier();
	}

	pub fn declaring_type(&self) -> javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
		let type_declaration: Optional = self.wrapped_node.find_ancestor(java::lang::class_of::<TypeDeclaration>());
		if type_declaration.isPresent() {
			return JavaParserFacade::get(self.type_solver).get_type_declaration(&type_declaration.get());
		}
		return Err(IllegalStateException::new());
	}

	pub fn to_ast(&self) -> java::util::Optional {
		return Optional::ofNullable(self.wrapped_node);
	}
}

impl crate::com::github::javaparser::resolution::declarations::resolved_field_declaration::ResolvedFieldDeclaration for JavaParserFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_value_declaration::ResolvedValueDeclaration for JavaParserFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::resolved_declaration::ResolvedDeclaration for JavaParserFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::associable_to_a_s_t::AssociableToAST for JavaParserFieldDeclaration {}

impl crate::com::github::javaparser::resolution::declarations::has_access_specifier::HasAccessSpecifier for JavaParserFieldDeclaration {}