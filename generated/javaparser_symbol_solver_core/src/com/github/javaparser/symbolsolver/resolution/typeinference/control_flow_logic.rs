use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
use javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
use javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use javaparser_core::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
use javaparser_core::com::github::javaparser::ast::stmt;
use javaparser_core::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use javaparser_core::com::github::javaparser::ast::visitor::generic_visitor_adapter::GenericVisitorAdapter;
use java::util::List;

/// Consider Control Flow to determine which statements are reachable.
/// Except for the special treatment of while, do, and for statements whose condition expression has the constant value
/// true, the values of expressions are not taken into account in the flow analysis.
/// See JLS 14.21
/// @author Federico Tomassetti
pub struct ControlFlowLogic;

impl ControlFlowLogic {
	pub fn get_instance() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::control_flow_logic::ControlFlowLogic {
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::control_flow_logic::instance;
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::control_flow_logic::ControlFlowLogic {
		let mut self_ = ControlFlowLogic;
		self_
	}

	/// A break statement with no label attempts to transfer control to the innermost enclosing switch, while, do, or
	/// for statement of the immediately enclosing method or initializer; this statement, which is called the break
	/// target, then immediately completes normally.
	/// A break statement with label Identifier attempts to transfer control to the enclosing labeled statement (§14.7)
	/// that has the same Identifier as its label; this statement, which is called the break target, then immediately
	/// completes normally. In this case, the break target need not be a switch, while, do, or for statement.
	pub fn break_target(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt) -> javaparser_core::com::github::javaparser::ast::stmt::statement::Statement {
		return Err(UnsupportedOperationException::new());
	}

	/// A reachable break statement exits a statement if, within the break target, either there are no try statements
	/// whose try blocks contain the break statement, or there are try statements whose try blocks contain the break
	/// statement and all finally clauses of those try statements can complete normally.
	pub fn exit_the_statement(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt) -> bool {
		if !self.is_reachable(break_stmt) {
			return false;
		}
		let break_target: Statement = self.break_target(break_stmt)?;
		for try_stmt in self.contained_try_stmts(break_target)? {
			if self.contains(&try_stmt.get_try_block(), break_stmt)? {
				if !try_stmt.get_finally_block().isPresent() && !self.can_complete_normally(&try_stmt.get_finally_block().get()) {
					return false;
				}
			}
		}
		return true;
	}

	pub fn continue_a_do_statement(&self, continue_stmt: &javaparser_core::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt, do_stmt: &javaparser_core::com::github::javaparser::ast::stmt::do_stmt::DoStmt) -> bool {
		for try_stmt in self.contained_try_stmts(continue_stmt)? {
			if self.contains(&try_stmt.get_try_block(), continue_stmt)? {
				if !try_stmt.get_finally_block().isPresent() && !self.can_complete_normally(&try_stmt.get_finally_block().get()) {
					return false;
				}
			}
		}
		return true;
	}

	fn contains(&self, container: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement, contained: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	fn contained_try_stmts(&self, statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> java::util::List {
		return Err(UnsupportedOperationException::new());
	}

	fn parent_is<P>(&self, node: &javaparser_core::com::github::javaparser::ast::node::Node, parent_class: &java::lang::Class) -> bool {
		if node.get_parent_node().isPresent() {
			return parent_class.isInstance(&node.get_parent_node().get());
		}
		return false;
	}

	// See JLS 14.21
	pub fn can_complete_normally(&self, statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> bool {
		if !self.is_reachable(statement) {
			return false;
		}
		let visitor: GenericVisitor<Boolean, Void> = Anon::new();
		return statement.accept(visitor, null);
	}

	fn is_reachable_because_of_position(&self, statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	pub fn is_reachable(&self, statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> bool {
		let visitor: GenericVisitor<Boolean, Void> = Anon_2::new();
		return statement.accept(visitor, null);
	//
	//
	//
	//        A switch statement can complete normally iff at least one of the following is
	// true:
	// – The switch block is empty or contains only switch labels.
	// – The last statement in the switch block can complete normally.
	// – There is at least one switch label after the last switch block statement group. – The switch block does not
	// contain a default label.
	// – There is a reachable break statement that exits the switch statement.
	//        BLOCKS AND STATEMENTS Unreachable Statements 14.21
	//
	// A switch block is reachable iff its switch statement is reachable.
	//
	//        A statement in a switch block is reachable iff its switch statement is reachable
	// and at least one of the following is true:
	// – It bears a case or default label.
	// – There is a statement preceding it in the switch block and that preceding statement can complete normally.
	//
	// A while statement can complete normally iff at least one of the following is true:
	// – Thewhilestatementisreachableandtheconditionexpressionisnotaconstant
	// expression (§15.28) with value true.
	// – There is a reachable break statement that exits the while statement.
	//        The contained statement is reachable iff the while statement is reachable and the condition expression
	// is not a constant expression whose value is false.
	//
	//        A do statement can complete normally iff at least one of the following is true:
	// – The contained statement can complete normally and the condition expression
	// is not a constant expression (§15.28) with value true.
	// – The do statement contains a reachable continue statement with no label, and the do statement is the
	// innermost while, do, or for statement that contains that continue statement, and the continue statement
	// continues that do statement, and the condition expression is not a constant expression with value true.
	// – The do statement contains a reachable continue statement with a label L, and the do statement has label L,
	// and the continue statement continues that do statement, and the condition expression is not a constant
	// expression with value true.
	// – There is a reachable break statement that exits the do statement.
	//        The contained statement is reachable iff the do statement is reachable.
	//
	//        A basic for statement can complete normally iff at least one of the following
	// is true:
	// – The for statement is reachable, there is a condition expression, and the
	// condition expression is not a constant expression (§15.28) with value true.
	// – There is a reachable break statement that exits the for statement.
	//        The contained statement is reachable iff the for statement is reachable and the condition expression
	// is not a constant expression whose value is false.
	//
	// • An enhanced for statement can complete normally iff it is reachable.
	//
	// • A break, continue, return, or throw statement cannot complete normally.
	//
	// • A synchronized statement can complete normally iff the contained statement can complete normally.
	//        The contained statement is reachable iff the synchronized statement is reachable.
	//
	// • A try statement can complete normally iff both of the following are true:
	// – The try block can complete normally or any catch block can complete
	// normally.
	// – Ifthetrystatementhasafinallyblock,thenthefinallyblockcancomplete normally.
	//
	// • The try block is reachable iff the try statement is reachable.
	//
	// • A catch block C is reachable iff both of the following are true:
	// – Either the type of C's parameter is an unchecked exception type or Exception or a superclass of Exception,
	// or some expression or throw statement in the try block is reachable and can throw a checked exception whose
	// type is assignable to the type of C's parameter. (An expression is reachable iff the innermost statement
	// containing it is reachable.)
	// See §15.6 for normal and abrupt completion of expressions.
	// – There is no earlier catch block A in the try statement such that the type of C's
	// parameter is the same as or a subclass of the type of A's parameter.
	// • The Block of a catch block is reachable iff the catch block is reachable.
	// • If a finally block is present, it is reachable iff the try statement is reachable.
	//        One might expect the if statement to be handled in the following manner:
	// • An if-then statement can complete normally iff at least one of the following is true:
	// – The if-then statement is reachable and the condition expression is not a constant expression whose value is
	// true.
	// – The then-statement can complete normally.
	//        The then-statement is reachable iff the if-then statement is reachable and the
	// condition expression is not a constant expression whose value is false.
	// • An if-then-else statement can complete normally iff the then-statement can complete normally or the
	// else-statement can complete normally.
	//        BLOCKS AND STATEMENTS Unreachable Statements 14.21
	// The then-statement is reachable iff the if-then-else statement is reachable and the condition expression is
	// not a constant expression whose value is false.
	//        The else-statement is reachable iff the if-then-else statement is reachable and the condition
	// expression is not a constant expression whose value is true.
	//        This approach would be consistent with the treatment of other control structures. However, in order to
	// allow the if statement to be used conveniently for "conditional compilation" purposes, the actual rules
	// differ.
	// FIXME
	// throw new UnsupportedOperationException();
	}
}

static instance: crate::com::github::javaparser::symbolsolver::resolution::typeinference::control_flow_logic::ControlFlowLogic = ControlFlowLogic::new();

struct Anon;

impl Anon {
	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// An empty block that is not a switch block can complete normally iff it is reachable
		if n.is_empty() && !self.parent_is(statement, java::lang::class_of::<SwitchStmt>()) {
			return self.is_reachable(statement);
		}
		// it can complete normally.
		if !n.is_empty() && !self.parent_is(statement, java::lang::class_of::<SwitchStmt>()) {
			return self.can_complete_normally(&n.get_statement(n.get_statements().size() - 1));
		}
		return Err(UnsupportedOperationException::new());
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// – There is a reachable break statement that exits the labeled statement.
		return Err(UnsupportedOperationException::new());
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// An empty statement can complete normally iff it is reachable.
		return self.is_reachable(n);
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// A local class declaration statement can complete normally if it is reachable.
		return self.is_reachable(n);
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// A local record declaration statement can complete normally if it is reachable.
		return self.is_reachable(n);
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::if_stmt::IfStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		if n.get_else_stmt().isPresent() {
			// complete normally or the else-statement can complete normally.
			return self.can_complete_normally(&n.get_then_stmt()) || self.can_complete_normally(&n.get_else_stmt().get());
		}
		return self.is_reachable(n);
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// An assert statement can complete normally iff it is reachable.
		return self.is_reachable(n);
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// A local variable declaration statement can complete normally iff it is reachable.
		if java::lang::instance_of::<VariableDeclarationExpr>(n.get_expression()) {
			let expr: VariableDeclarationExpr = n.get_expression() as VariableDeclarationExpr;
			return self.is_reachable(n);
		}
		// An expression statement can complete normally iff it is reachable.
		return self.is_reachable(n);
	}
}

struct Anon_2;

impl Anon_2 {
	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		// reachable
		if statement.get_parent_node().isPresent() {
			if java::lang::instance_of::<ConstructorDeclaration>(statement.get_parent_node().get()) {
				return true;
			}
			if java::lang::instance_of::<MethodDeclaration>(statement.get_parent_node().get()) {
				return true;
			}
			if java::lang::instance_of::<InitializerDeclaration>(statement.get_parent_node().get()) {
				return true;
			}
		}
		return self.is_reachable_because_of_position(statement)?;
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		return self.base.visit(n, arg);
	}

	pub fn visit(&self, n: &javaparser_core::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt, arg: &java::lang::Void) -> java::lang::Boolean {
		return self.base.visit(n, arg);
	}
}