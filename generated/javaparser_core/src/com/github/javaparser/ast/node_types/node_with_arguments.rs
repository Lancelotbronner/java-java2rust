use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseExpression;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use java::util::function::Function;

/// A node with arguments.
pub trait NodeWithArguments<N: crate::com::github::javaparser::ast::node::Node> {
	fn set_arguments(&self, arguments: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn get_arguments(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn get_argument(&self, i: i32) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		return self.get_arguments().get(i);
	}

	fn add_argument(&self, arg: &java::lang::String) -> N {
		return self.add_argument(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_expression(arg));
	}

	fn add_argument(&self, arg: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N {
		self.get_arguments().add(arg);
		return self as N;
	}

	fn set_argument(&self, i: i32, arg: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N {
		self.get_arguments().set(i, arg)?;
		return self as N;
	}

	/*
	     * Returns the position of the argument in the object's argument list.
	     */
	fn get_argument_position(&self, argument: &crate::com::github::javaparser::ast::expr::expression::Expression) -> i32 {
		return self.get_argument_position(argument, |expr| expr)?;
	}

	/*
	     * Returns the position of the {@code argument} in the object's argument
	     * list, after converting the argument using the given {@code converter}
	     * function.
	     */
	fn get_argument_position(&self, argument: &crate::com::github::javaparser::ast::expr::expression::Expression, converter: &java::util::function::Function) -> i32 {
		if argument == null {
			return Err(IllegalStateException::new());
		}
		for i in 0..self.get_arguments().size() {
			let mut expression: Expression = self.get_arguments().get(i);
			expression = converter.apply(expression);
			if expression == argument {
				return i;
			}
		}
		return Err(IllegalStateException::new());
	}
}