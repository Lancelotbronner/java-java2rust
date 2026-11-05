use crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr;
use crate::com::github::javaparser::ast::expr::literal_string_value_expr::LiteralStringValueExpr;
use crate::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr;
use crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter;
use crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator;

pub trait NoBinaryIntegerLiteralsValidator: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator {}

pub struct NoBinaryIntegerLiteralsValidator {
	base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for NoBinaryIntegerLiteralsValidator {
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator::validate(n, arg);
		self.base.visit(n, arg);
	}
}

impl crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for NoBinaryIntegerLiteralsValidator {
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) { node.accept(self, problem_reporter) }
}

impl crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator for NoBinaryIntegerLiteralsValidator {

}

impl NoBinaryIntegerLiteralsValidator {
	fn validate(n: &crate::com::github::javaparser::ast::expr::literal_string_value_expr::LiteralStringValueExpr, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_value().toUpperCase().startsWith("0B") {
			arg.report(n, "Binary literal values are not supported.");
		}
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for NoBinaryIntegerLiteralsValidator {}

impl crate::com::github::javaparser::ast::validator::validator::Validator for NoBinaryIntegerLiteralsValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for NoBinaryIntegerLiteralsValidator {}

impl java::util::function::BiConsumer for NoBinaryIntegerLiteralsValidator {}