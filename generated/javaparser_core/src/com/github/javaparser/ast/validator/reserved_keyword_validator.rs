use crate::com::github::javaparser::ast::validator::*;
use java::lang::*;
use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::ast::expr::name::Name;
use crate::com::github::javaparser::ast::expr::simple_name::SimpleName;

/// Validates that identifiers are not keywords - this for the few keywords that the parser
/// accepts because they were added after Java 1.0.
pub trait ReservedKeywordValidator: VisitorValidator {}

pub struct ReservedKeywordValidator {
	base: VisitorValidator,
	keyword: String,
	error: String,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for ReservedKeywordValidator {
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
	fn visit(&self, n: &Name, arg: &ProblemReporter) {
		if n.get_identifier().equals(self.keyword) {
			arg.report(n, self.error);
		}
		self.base.visit(n, arg);
	}
}

impl VisitorValidator for ReservedKeywordValidator {
	fn accept(&self, node: &Node, problem_reporter: &ProblemReporter) { node.accept(self, problem_reporter) }
}

impl ReservedKeywordValidator for ReservedKeywordValidator {

}

impl ReservedKeywordValidator {
	pub fn new(keyword: &String) -> ReservedKeywordValidator {
		let mut self_ = ReservedKeywordValidator {
			base: VisitorValidator::new(),
			keyword: null,
			error: null,
		};

		self_.keyword = keyword;
		self_.error = crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("'%s' cannot be used as an identifier as it is a keyword.", keyword);
		self_
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for ReservedKeywordValidator {}

impl Validator for ReservedKeywordValidator {}

impl TypedValidator for ReservedKeywordValidator {}

impl java::util::function::BiConsumer for ReservedKeywordValidator {}