use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::name::Name;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
use crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter;
use crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator;

pub trait UnderscoreKeywordValidator: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator {}

pub struct UnderscoreKeywordValidator {
	base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for UnderscoreKeywordValidator {
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator::validate_identifier(n, &n.get_identifier(), arg);
		self.base.visit(n, arg);
	}
}

impl crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for UnderscoreKeywordValidator {
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) { node.accept(self, problem_reporter) }
}

impl crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator for UnderscoreKeywordValidator {

}

impl UnderscoreKeywordValidator {
	fn validate_identifier(n: &crate::com::github::javaparser::ast::node::Node, id: &java::lang::String, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "_".equals(id) {
			arg.report(n, "'_' is a reserved keyword.");
		}
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for UnderscoreKeywordValidator {}

impl crate::com::github::javaparser::ast::validator::validator::Validator for UnderscoreKeywordValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for UnderscoreKeywordValidator {}

impl java::util::function::BiConsumer for UnderscoreKeywordValidator {}