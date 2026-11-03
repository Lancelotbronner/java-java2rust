use crate::com::github::javaparser::utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::ast::expr::Name;
use crate::com::github::javaparser::ast::expr::SimpleName;

/// Validates that identifiers are not keywords - this for the few keywords that the parser
/// accepts because they were added after Java 1.0.
pub trait ReservedKeywordValidator: com::github::javaparser::ast::validator::visitor_validator::VisitorValidator {}

pub struct ReservedKeywordValidator {
	keyword: java::lang::String,
	error: java::lang::String,
}

impl com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for ReservedKeywordValidator {
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
}

impl com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for ReservedKeywordValidator {
	fn accept(&self, node: null, problem_reporter: null)nullnull
}

impl com::github::javaparser::ast::validator::reserved_keyword_validator::ReservedKeywordValidator for ReservedKeywordValidator {

}

impl ReservedKeywordValidator {
	pub fn new(keyword: &java::lang::String) -> com::github::javaparser::ast::validator::reserved_keyword_validator::ReservedKeywordValidator {
		self.keyword = keyword;
		self.error = com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("'%s' cannot be used as an identifier as it is a keyword.", keyword);
	}
}

impl com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for ReservedKeywordValidator {}

impl com::github::javaparser::ast::validator::validator::Validator for ReservedKeywordValidator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for ReservedKeywordValidator {}

impl java::util::function::BiConsumer for ReservedKeywordValidator {}