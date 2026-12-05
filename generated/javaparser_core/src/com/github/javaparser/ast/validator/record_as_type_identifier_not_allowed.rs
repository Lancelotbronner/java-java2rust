use crate::com::github::javaparser::ast::validator::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use crate::com::github::javaparser::ast::expr::name::Name;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;

/// Validates that "record" cannot be used as identifier for type declarations (e.g., classes, enums, and records).
/// For details, see <a href="https://openjdk.java.net/jeps/395">JEP 395</a>
pub trait RecordAsTypeIdentifierNotAllowed: VisitorValidator {
	fn valid_usage(&self, node: &Node) -> bool;
}

pub struct RecordAsTypeIdentifierNotAllowed {
	base: VisitorValidator,
	error: String,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for RecordAsTypeIdentifierNotAllowed {
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if "record".equals(&n.get_identifier()) && !self.valid_usage(n) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
}

impl VisitorValidator for RecordAsTypeIdentifierNotAllowed {
	fn accept(&self, node: &Node, problem_reporter: &ProblemReporter) { node.accept(self, problem_reporter) }
}

impl RecordAsTypeIdentifierNotAllowed for RecordAsTypeIdentifierNotAllowed {
	fn valid_usage(&self, node: &Node) -> bool {
		if !node.get_parent_node().isPresent() {
			return true;
		}
		let parent: Node = node.get_parent_node().get();
		return !(java::lang::instance_of::<TypeDeclaration>(parent));
	}
}

impl RecordAsTypeIdentifierNotAllowed {
	pub fn new() -> RecordAsTypeIdentifierNotAllowed {
		let mut self_ = RecordAsTypeIdentifierNotAllowed {
			base: VisitorValidator::new(),
			error: null,
		};

		self_.error = "'record' is a restricted identifier and cannot be used for type declarations";
		self_
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for RecordAsTypeIdentifierNotAllowed {}

impl Validator for RecordAsTypeIdentifierNotAllowed {}

impl TypedValidator for RecordAsTypeIdentifierNotAllowed {}

impl java::util::function::BiConsumer for RecordAsTypeIdentifierNotAllowed {}