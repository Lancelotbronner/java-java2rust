use javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demandParentNode;
use javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::stmt;
use javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use javaparser_core::com::github::javaparser::resolution::context::Context;
use javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::contexts;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::declarators;
use java::util::Optional;

/// @author Federico Tomassetti
pub struct JavaParserFactory;

impl JavaParserFactory {
	pub fn get_context(node: &javaparser_core::com::github::javaparser::ast::node::Node, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::context::Context {
		if node == null {
			return Err(NullPointerException::new("Node should not be null"));
		}
		if java::lang::instance_of::<ArrayAccessExpr>(node) {
			return ArrayAccessExprContext::new(node as ArrayAccessExpr, type_solver);
		}
		if java::lang::instance_of::<AnnotationDeclaration>(node) {
			return AnnotationDeclarationContext::new(node as AnnotationDeclaration, type_solver);
		}
		if java::lang::instance_of::<BinaryExpr>(node) {
			return BinaryExprContext::new(node as BinaryExpr, type_solver);
		}
		if java::lang::instance_of::<BlockStmt>(node) {
			return BlockStmtContext::new(node as BlockStmt, type_solver);
		}
		if java::lang::instance_of::<CompilationUnit>(node) {
			return CompilationUnitContext::new(node as CompilationUnit, type_solver);
		}
		if java::lang::instance_of::<EnclosedExpr>(node) {
			return EnclosedExprContext::new(node as EnclosedExpr, type_solver);
		}
		if java::lang::instance_of::<ForEachStmt>(node) {
			return ForEachStatementContext::new(node as ForEachStmt, type_solver);
		}
		if java::lang::instance_of::<ForStmt>(node) {
			return ForStatementContext::new(node as ForStmt, type_solver);
		}
		if java::lang::instance_of::<IfStmt>(node) {
			return IfStatementContext::new(node as IfStmt, type_solver);
		}
		if java::lang::instance_of::<WhileStmt>(node) {
			return WhileStatementContext::new(node as WhileStmt, type_solver);
		}
		if java::lang::instance_of::<DoStmt>(node) {
			return DoStatementContext::new(node as DoStmt, type_solver);
		}
		if java::lang::instance_of::<InstanceOfExpr>(node) {
			return InstanceOfExprContext::new(node as InstanceOfExpr, type_solver);
		}
		if java::lang::instance_of::<LambdaExpr>(node) {
			return LambdaExprContext::new(node as LambdaExpr, type_solver);
		}
		if java::lang::instance_of::<MethodDeclaration>(node) {
			return MethodContext::new(node as MethodDeclaration, type_solver);
		}
		if java::lang::instance_of::<ConstructorDeclaration>(node) {
			return ConstructorContext::new(node as ConstructorDeclaration, type_solver);
		}
		if java::lang::instance_of::<ClassOrInterfaceDeclaration>(node) {
			return ClassOrInterfaceDeclarationContext::new(node as ClassOrInterfaceDeclaration, type_solver);
		}
		if java::lang::instance_of::<MethodCallExpr>(node) {
			return MethodCallExprContext::new(node as MethodCallExpr, type_solver);
		}
		if java::lang::instance_of::<MethodReferenceExpr>(node) {
			return MethodReferenceExprContext::new(node as MethodReferenceExpr, type_solver);
		}
		if java::lang::instance_of::<EnumDeclaration>(node) {
			return EnumDeclarationContext::new(node as EnumDeclaration, type_solver);
		}
		if java::lang::instance_of::<RecordDeclaration>(node) {
			return RecordDeclarationContext::new(node as RecordDeclaration, type_solver);
		}
		if java::lang::instance_of::<FieldAccessExpr>(node) {
			return FieldAccessContext::new(node as FieldAccessExpr, type_solver);
		}
		if java::lang::instance_of::<SwitchEntry>(node) {
			return SwitchEntryContext::new(node as SwitchEntry, type_solver);
		}
		if java::lang::instance_of::<TryStmt>(node) {
			return TryWithResourceContext::new(node as TryStmt, type_solver);
		}
		if java::lang::instance_of::<Statement>(node) {
			return StatementContext::new(node as Statement, type_solver);
		}
		if java::lang::instance_of::<CatchClause>(node) {
			return CatchClauseContext::new(node as CatchClause, type_solver);
		}
		if java::lang::instance_of::<UnaryExpr>(node) {
			return UnaryExprContext::new(node as UnaryExpr, type_solver);
		}
		if java::lang::instance_of::<VariableDeclarator>(node) {
			return VariableDeclaratorContext::new(node as VariableDeclarator, type_solver);
		}
		if java::lang::instance_of::<VariableDeclarationExpr>(node) {
			return VariableDeclarationExprContext::new(node as VariableDeclarationExpr, type_solver);
		}
		if java::lang::instance_of::<ObjectCreationExpr>(node) && (node as ObjectCreationExpr).get_anonymous_class_body().isPresent() {
			return AnonymousClassDeclarationContext::new(node as ObjectCreationExpr, type_solver);
		}
		if java::lang::instance_of::<ObjectCreationExpr>(node) {
			return ObjectCreationContext::new(node as ObjectCreationExpr, type_solver);
		}
		if java::lang::instance_of::<ConditionalExpr>(node) {
			return ConditionalExprContext::new(node as ConditionalExpr, type_solver);
		}
		if java::lang::instance_of::<NameExpr>(node) {
			// in order to prevent a infinite loop if the name is the same as the field (ie x.x, x.y.x, or x.y.z.x)
			if node.get_parent_node().isPresent() && java::lang::instance_of::<FieldAccessExpr>(node.get_parent_node().get()) {
				let mut ancestor: Node = node.get_parent_node().get();
				while ancestor.get_parent_node().isPresent() {
					ancestor = ancestor.get_parent_node().get();
					if !(java::lang::instance_of::<FieldAccessExpr>(ancestor)) {
						break;
					}
				}
				return crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory::get_context(ancestor, type_solver)?;
			}
			if node.get_parent_node().isPresent() && java::lang::instance_of::<ObjectCreationExpr>(node.get_parent_node().get()) && node.get_parent_node().get().get_parent_node().isPresent() {
				return crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory::get_context(&node.get_parent_node().get().get_parent_node().get(), type_solver)?;
			}
		}
		/* final */ let parent_node: Node = javaparser_core::com::github::javaparser::resolution::navigator::Navigator::demand_parent_node(node);
		if java::lang::instance_of::<ClassOrInterfaceType>(node) && java::lang::instance_of::<ClassOrInterfaceDeclaration>(parent_node) {
			let parent_declaration: ClassOrInterfaceDeclaration = parent_node as ClassOrInterfaceDeclaration;
			if parent_declaration.get_implemented_types().contains(node) || parent_declaration.get_extended_types().contains(node) {
				// should not be searched so use limited context.
				return ClassOrInterfaceDeclarationExtendsContext::new(parent_declaration, type_solver);
			}
		}
		return crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_factory::JavaParserFactory::get_context(parent_node, type_solver)?;
	}

	pub fn get_symbol_declarator(node: &javaparser_core::com::github::javaparser::ast::node::Node, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::symbol_declarator::SymbolDeclarator {
		if java::lang::instance_of::<FieldDeclaration>(node) {
			return FieldSymbolDeclarator::new(node as FieldDeclaration, type_solver);
		}
		if java::lang::instance_of::<Parameter>(node) {
			return ParameterSymbolDeclarator::new(node as Parameter, type_solver);
		}
		if java::lang::instance_of::<TypePatternExpr>(node) {
			return TypePatternSymbolDeclarator::new(node as TypePatternExpr, type_solver);
		}
		if java::lang::instance_of::<ExpressionStmt>(node) {
			let expression_stmt: ExpressionStmt = node as ExpressionStmt;
			if expression_stmt.get_expression().is_variable_declaration_expr() {
				return VariableSymbolDeclarator::new(&expression_stmt.get_expression().as_variable_declaration_expr()?, type_solver);
			}
			return NoSymbolDeclarator::new(expression_stmt, type_solver);
		}
		if java::lang::instance_of::<ForEachStmt>(node) {
			let foreach_stmt: ForEachStmt = node as ForEachStmt;
			return VariableSymbolDeclarator::new(&foreach_stmt.get_variable(), type_solver);
		}
		if java::lang::instance_of::<ForStmt>(node) {
			let for_stmt: ForStmt = node as ForStmt;
			let variable_decl: Optional = for_stmt.get_initialization().stream().filter(|expr| expr.is_variable_declaration_expr()).map(|expr| expr.as_variable_declaration_expr()?).findFirst();
			if variable_decl.isPresent() {
				return VariableSymbolDeclarator::new(&variable_decl.get(), type_solver);
			}
		}
		return NoSymbolDeclarator::new(node, type_solver);
	}
}