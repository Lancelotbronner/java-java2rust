use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use crate::com::github::javaparser::ast::expr::name::Name;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;

/// Validates that "record" cannot be used as identifier for type declarations (e.g., classes, enums, and records).
/// For details, see <a href="https://openjdk.java.net/jeps/395">JEP 395</a>
pub trait RecordAsTypeIdentifierNotAllowed: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator {
	fn valid_usage(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool;
}

pub struct RecordAsTypeIdentifierNotAllowed {
	base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator,
	error: java::lang::String,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for RecordAsTypeIdentifierNotAllowed {
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
}

impl crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for RecordAsTypeIdentifierNotAllowed {
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) { node.accept(self, problem_reporter) }
}

impl crate::com::github::javaparser::ast::validator::record_as_type_identifier_not_allowed::RecordAsTypeIdentifierNotAllowed for RecordAsTypeIdentifierNotAllowed {
	fn valid_usage(&self, node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if !node.get_parent_node().isPresent() {
			return true;
		}
		let parent: Node = node.get_parent_node().get();
		return !(java::lang::instance_of::<TypeDeclaration>(parent));
	}
}

impl RecordAsTypeIdentifierNotAllowed {
	pub fn new() -> crate::com::github::javaparser::ast::validator::record_as_type_identifier_not_allowed::RecordAsTypeIdentifierNotAllowed {
		let mut self_ = RecordAsTypeIdentifierNotAllowed {
			base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator::new(),
			error: null,
		};

		self_.error = "'record' is a restricted identifier and cannot be used for type declarations";
		self_
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for RecordAsTypeIdentifierNotAllowed {}

impl crate::com::github::javaparser::ast::validator::validator::Validator for RecordAsTypeIdentifierNotAllowed {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for RecordAsTypeIdentifierNotAllowed {}

impl java::util::function::BiConsumer for RecordAsTypeIdentifierNotAllowed {}