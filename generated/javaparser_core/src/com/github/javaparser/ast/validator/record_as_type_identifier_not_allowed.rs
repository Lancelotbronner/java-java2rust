use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::body::TypeDeclaration;
use crate::com::github::javaparser::ast::expr::Name;
use crate::com::github::javaparser::ast::expr::SimpleName;

/// Validates that "record" cannot be used as identifier for type declarations (e.g., classes, enums, and records).
/// For details, see <a href="https://openjdk.java.net/jeps/395">JEP 395</a>
pub trait RecordAsTypeIdentifierNotAllowed: com::github::javaparser::ast::validator::visitor_validator::VisitorValidator {
	fn valid_usage(&self, node: &com::github::javaparser::ast::node::Node) -> bool;
}

pub struct RecordAsTypeIdentifierNotAllowed {
	error: String,
}

impl com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for RecordAsTypeIdentifierNotAllowed {
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
	fn visit(&self, n: &com::github::javaparser::ast::expr::name::Name, arg: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		super.visit(n, arg);
	}
}

impl com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for RecordAsTypeIdentifierNotAllowed {
	fn accept(&self, node: null, problem_reporter: null)nullnull
}

impl com::github::javaparser::ast::validator::record_as_type_identifier_not_allowed::RecordAsTypeIdentifierNotAllowed for RecordAsTypeIdentifierNotAllowed {
	fn valid_usage(&self, node: &com::github::javaparser::ast::node::Node) -> bool {
		if !node.get_parent_node().isPresent() {
			return true;
		}
		let parent: Node = node.get_parent_node().get();
		return !(parent instanceof TypeDeclaration);
	}
}

impl RecordAsTypeIdentifierNotAllowed {
	pub fn new() -> com::github::javaparser::ast::validator::record_as_type_identifier_not_allowed::RecordAsTypeIdentifierNotAllowed {
		self.error = "'record' is a restricted identifier and cannot be used for type declarations";
	}
}

impl com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for RecordAsTypeIdentifierNotAllowed {}

impl com::github::javaparser::ast::validator::validator::Validator for RecordAsTypeIdentifierNotAllowed {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for RecordAsTypeIdentifierNotAllowed {}

impl /* Java */ java::util::function::BiConsumer /**/ for RecordAsTypeIdentifierNotAllowed {}