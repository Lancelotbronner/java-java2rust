use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseStatement;
use crate::com::github::javaparser::java_parser::JavaParser;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::expr::name_expr::NameExpr;
use crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
use crate::com::github::javaparser::ast::stmt::statement::Statement;

/// A node that contains a list of statements.
pub trait NodeWithStatements<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_statements(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn get_statement(&self, i: i32) -> crate::com::github::javaparser::ast::stmt::statement::Statement {
		return self.get_statements().get(i);
	}

	fn set_statement(&self, i: i32, statement: &crate::com::github::javaparser::ast::stmt::statement::Statement) -> N {
		self.get_statements().set(i, statement)?;
		return self as N;
	}

	fn set_statements(&self, statements: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn add_statement(&self, statement: &crate::com::github::javaparser::ast::stmt::statement::Statement) -> N {
		self.get_statements().add(statement);
		return self as N;
	}

	fn add_statement(&self, index: i32, statement: &crate::com::github::javaparser::ast::stmt::statement::Statement) -> N {
		self.get_statements().add(index, statement);
		return self as N;
	}

	fn add_statement(&self, expr: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N {
		return self.add_statement(ExpressionStmt::new(expr));
	}

	/// It will use {@link JavaParser#parseStatement(String)} inside, so it should end with a semicolon
	fn add_statement(&self, statement: &java::lang::String) -> N {
		return self.add_statement(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_statement(statement));
	}

	fn add_statement(&self, index: i32, expr: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N {
		let stmt: Statement = ExpressionStmt::new(expr);
		return self.add_statement(index, stmt);
	}

	fn add_and_get_statement<A>(&self, statement: A) -> A {
		self.get_statements().add(statement);
		return statement;
	}

	fn add_and_get_statement(&self, index: i32, statement: &crate::com::github::javaparser::ast::stmt::statement::Statement) -> crate::com::github::javaparser::ast::stmt::statement::Statement {
		self.get_statements().add(index, statement);
		return statement;
	}

	fn add_and_get_statement(&self, expr: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt {
		let statement: ExpressionStmt = ExpressionStmt::new(expr);
		return self.add_and_get_statement(statement);
	}

	fn add_and_get_statement(&self, statement: &java::lang::String) -> crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt {
		return self.add_and_get_statement(NameExpr::new(statement));
	}

	/// @return true if there are no statements contained in this node.
	fn is_empty(&self) -> bool {
		return self.get_statements().is_empty();
	}

	fn copy_statements(&self, node_list: &crate::com::github::javaparser::ast::node_list::NodeList) -> N {
		for n in node_list {
			self.add_statement(&n.clone());
		}
		return self as N;
	}

	fn copy_statements(&self, other: &crate::com::github::javaparser::ast::node_types::node_with_statements::NodeWithStatements) -> N {
		return self.copy_statements(&other.get_statements());
	}
}