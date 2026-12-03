use javaparser_core::com::github::javaparser::ast::expr::expression::Expression::EXCLUDE_ENCLOSED_EXPR;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression::IS_NOT_ENCLOSED_EXPR;
use javaparser_core::com::github::javaparser::ast::stmt::switch_entry::Type::THROWS_STATEMENT;
use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::body::parameter::Parameter;
use javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use javaparser_core::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
use javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use javaparser_core::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution;
use javaparser_core::com::github::javaparser::resolution::declarations;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::logic::inference_context::InferenceContext;
use javaparser_core::com::github::javaparser::resolution::logic::method_resolution_logic::MethodResolutionLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::value::Value;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::null_type::NullType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::promotion::conditional_expr_handler::ConditionalExprHandler;
use javaparser_core::com::github::javaparser::resolution::types::resolved_array_type::ResolvedArrayType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_void_type::ResolvedVoidType;
use crate::com::github::javaparser::symbolsolver::resolution::symbol_solver::SymbolSolver;
use crate::com::github::javaparser::symbolsolver::resolution::promotion::conditional_expr_resolver::ConditionalExprResolver;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::least_upper_bound_logic::LeastUpperBoundLogic;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper;
use javaparser_core::com::github::javaparser::utils::log::Log;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
// use com::google::common::collect::ImmutableList;  // no such package in this run
use java::util::List;
use java::util::Objects;
use java::util::Optional;
use java::util::Set;
use java::util::stream::Collectors;

pub trait TypeExtractor: crate::com::github::javaparser::symbolsolver::javaparsermodel::default_visitor_adapter::DefaultVisitorAdapter {
	fn is_compatible(&self, resolved_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, primitive_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType) -> bool;
	/// Java Parser can't differentiate between packages, internal types, and fields.
	/// All three are lumped together into FieldAccessExpr. We need to differentiate them.
	fn solve_dot_expression_type(&self, parent_type: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, node: &javaparser_core::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	/// Finds the first YieldStmt that belongs to the given SwitchExpr (not to a nested switch).
	fn find_yield_for_switch(&self, search_root: &javaparser_core::com::github::javaparser::ast::node::Node, target_switch: &javaparser_core::com::github::javaparser::ast::expr::switch_expr::SwitchExpr) -> java::util::Optional;
	fn resolve_lambda(&self, node: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, result: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn create_solver(&self) -> javaparser_core::com::github::javaparser::resolution::solver::Solver;
}

pub struct TypeExtractor {
	base: crate::com::github::javaparser::symbolsolver::javaparsermodel::default_visitor_adapter::DefaultVisitorAdapter,
	string_reference_type: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	facade: crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade,
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::default_visitor_adapter::DefaultVisitorAdapter for TypeExtractor {
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
	fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, solve_lambdas: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<FieldDeclaration>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node)) {
			return self.facade.convert_to_usage(&node.get_type())?;
		}
		return Err(UnsupportedOperationException::new(&javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node).getClass().getCanonicalName()));
	}
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::type_extractor::TypeExtractor for TypeExtractor {
	fn is_compatible(&self, resolved_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, primitive_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType) -> bool { (resolved_type.is_primitive() && resolved_type.as_primitive()?.equals(primitive_type)) || (resolved_type.is_reference_type() && resolved_type.as_reference_type()?.is_unboxable_to(primitive_type)) }
	/// Java Parser can't differentiate between packages, internal types, and fields.
	/// All three are lumped together into FieldAccessExpr. We need to differentiate them.
	fn solve_dot_expression_type(&self, parent_type: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration, node: &javaparser_core::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if parent_type.is_enum() && parent_type.as_enum()?.has_enum_constant(&node.get_name().get_id()) {
			return parent_type.as_enum()?.get_enum_constant(&node.get_name().get_id()).get_type();
		}
		if parent_type.has_field(&node.get_name().get_id()) {
			return parent_type.get_field(&node.get_name().get_id())?.get_type();
		}
		if parent_type.has_internal_type(&node.get_name().get_id())? {
			return ReferenceTypeImpl::new(&parent_type.get_internal_type(&node.get_name().get_id())?);
		}
		return Err(UnsolvedSymbolException::new(&node.get_name().get_id()));
	}
	/// Finds the first YieldStmt that belongs to the given SwitchExpr (not to a nested switch).
	fn find_yield_for_switch(&self, search_root: &javaparser_core::com::github::javaparser::ast::node::Node, target_switch: &javaparser_core::com::github::javaparser::ast::expr::switch_expr::SwitchExpr) -> java::util::Optional { search_root.find_first(java::lang::class_of::<YieldStmt>(), |yield_stmt| yield_stmt.find_ancestor(java::lang::class_of::<SwitchExpr>()).map(|ancestor| ancestor == target_switch).or_else(false))? }
	fn resolve_lambda(&self, node: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, result: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		// We need to replace the type variables
		let ctx: Context = JavaParserFactory::get_context(node, self.type_solver)?;
		result = result.solve_generic_types(ctx);
		// method below.
		if result.is_array() {
			result = result.as_array_type()?.get_component_type();
		}
		// We should find out which is the functional method (e.g., apply) and replace the params of the
		// solveLambdas with it, to derive so the values. We should also consider the value returned by the
		// lambdas
		let functional_method: Optional = FunctionalInterfaceLogic::get_functional_method(result);
		if functional_method.isPresent() {
			let lambda_expr: LambdaExpr = node;
			let lambda_ctx: InferenceContext = InferenceContext::new(self.type_solver);
			let func_interface_ctx: InferenceContext = InferenceContext::new(self.type_solver);
			// At this point parameterType
			// if Function<T=? super Stream.T, ? extends map.R>
			// we should replace Stream.T
			let functional_interface_type: ResolvedType = ReferenceTypeImpl::undetermined_parameters(&functional_method.get().get_declaration().declaring_type());
			lambda_ctx.add_pair(result, functional_interface_type)?;
			let mut actual_type: ResolvedType;
			if java::lang::instance_of::<ExpressionStmt>(lambda_expr.get_body()) {
				actual_type = self.facade.get_type(&(lambda_expr.get_body() as ExpressionStmt).get_expression())?;
			} else if java::lang::instance_of::<BlockStmt>(lambda_expr.get_body()) {
				let block_stmt: BlockStmt = lambda_expr.get_body() as BlockStmt;
				// Get all the return statements in the lambda block
				let return_stmts: List = block_stmt.find_all(java::lang::class_of::<ReturnStmt>())?;
				if return_stmts.size() > 0 {
					let resolved_types: Set = return_stmts.stream().map(|return_stmt| return_stmt.get_expression().map(|e| self.facade.get_type(e)?).orElse(javaparser_core::com::github::javaparser::resolution::types::resolved_void_type::INSTANCE)).collect(&Collectors::toSet());
					actual_type = LeastUpperBoundLogic::of().lub(resolved_types)?;
				} else {
					actual_type = javaparser_core::com::github::javaparser::resolution::types::resolved_void_type::INSTANCE;
				}
			} else {
				return Err(UnsupportedOperationException::new("Cannot resolve the type of lambda expression body " + lambda_expr.get_body()));
			}
			let formal_type: ResolvedType = functional_method.get().return_type();
			// Infer the functional interfaces' return vs actual type
			func_interface_ctx.add_pair(formal_type, actual_type)?;
			// Substitute to obtain a new type
			let functional_type_with_return: ResolvedType = func_interface_ctx.resolve(&func_interface_ctx.add_single(functional_interface_type)?)?;
			// we don't need to bother inferring types
			if !(java::lang::instance_of::<ResolvedVoidType>(formal_type)) {
				lambda_ctx.add_pair(result, functional_type_with_return)?;
				result = lambda_ctx.resolve(&lambda_ctx.add_single(result)?)?;
			}
		}
		return result;
	}
	fn create_solver(&self) -> javaparser_core::com::github::javaparser::resolution::solver::Solver { SymbolSolver::new(self.type_solver) }
}

impl TypeExtractor {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, facade: &crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade) /* thrown(com.github.javaparser.resolution.UnsolvedSymbolException) */ -> crate::com::github::javaparser::symbolsolver::javaparsermodel::type_extractor::TypeExtractor {
		let mut self_ = TypeExtractor {
			base: crate::com::github::javaparser::symbolsolver::javaparsermodel::default_visitor_adapter::DefaultVisitorAdapter::new(),
			string_reference_type: null,
			type_solver: null,
			facade: null,
		};

		self_.typeSolver = type_solver;
		self_.facade = facade;
		// pre-calculate the String reference (optimization)
		// consider a LazyType to avoid having to systematically declare a ReflectionTypeSolver
		self_.string_reference_type = LazyType::new(|v| ReferenceTypeImpl::new(&type_solver.solve_type(crate::com::github::javaparser::symbolsolver::javaparsermodel::type_extractor::JAVA_LANG_STRING)?));
		self_
	}

	fn get_param_pos(node: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> i32 {
		let parent_node: Node = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node, javaparser_core::com::github::javaparser::ast::expr::expression::IS_NOT_ENCLOSED_EXPR);
		if java::lang::instance_of::<MethodCallExpr>(parent_node) {
			let call: MethodCallExpr = parent_node as MethodCallExpr;
			return call.get_argument_position(node, javaparser_core::com::github::javaparser::ast::expr::expression::EXCLUDE_ENCLOSED_EXPR)?;
		}
		return Err(IllegalArgumentException::new());
	}
}

impl crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor for TypeExtractor {}

static JAVA_LANG_STRING: java::lang::String = java::lang::class_of::<String>().getCanonicalName();