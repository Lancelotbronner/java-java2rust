use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::ast::expr::name::Name;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;

/// Validates that identifiers are not keywords - this for the few keywords that the parser
/// accepts because they were added after Java 1.0.
pub trait ReservedKeywordValidator: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator {}

pub struct ReservedKeywordValidator {
	base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator,
	keyword: java::lang::String,
	error: java::lang::String,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for ReservedKeywordValidator {
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
}

impl crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for ReservedKeywordValidator {
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) { node.accept(self, problem_reporter) }
}

impl crate::com::github::javaparser::ast::validator::reserved_keyword_validator::ReservedKeywordValidator for ReservedKeywordValidator {

}

impl ReservedKeywordValidator {
	pub fn new(keyword: &java::lang::String) -> crate::com::github::javaparser::ast::validator::reserved_keyword_validator::ReservedKeywordValidator {
		let mut self_ = ReservedKeywordValidator {
			base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator::new(),
			keyword: null,
			error: null,
		};

		self_.keyword = keyword;
		self_.error = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("'%s' cannot be used as an identifier as it is a keyword.", keyword);
		self_
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for ReservedKeywordValidator {}

impl crate::com::github::javaparser::ast::validator::validator::Validator for ReservedKeywordValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for ReservedKeywordValidator {}

impl java::util::function::BiConsumer for ReservedKeywordValidator {}