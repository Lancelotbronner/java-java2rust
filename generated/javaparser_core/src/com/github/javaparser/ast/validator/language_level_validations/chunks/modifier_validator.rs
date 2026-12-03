use crate::com::github::javaparser::ast::modifier::Keyword::*;
use java::util::Arrays::asList;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
use crate::com::github::javaparser::ast::modules::module_requires_directive::ModuleRequiresDirective;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;
use crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange;
use crate::com::github::javaparser::ast::stmt::catch_clause::CatchClause;
use crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter;
use crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator;
use crate::com::github::javaparser::utils::separated_item_string_builder::SeparatedItemStringBuilder;
use java::util::ArrayList;
use java::util::List;

/// Verifies that only allowed modifiers are used where modifiers are expected.
pub trait ModifierValidator: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator {
	fn validate_class_modifiers(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter);
	fn validate_interface_modifiers(&self, n: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter);
	fn validate_modifiers<T: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers+crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange>(&self, n: T, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter, allowed_modifiers: &mut [crate::com::github::javaparser::ast::modifier::Keyword]);
	fn remove_modifier_from_array(&self, m: &crate::com::github::javaparser::ast::modifier::Keyword, allowed_modifiers: &mut [crate::com::github::javaparser::ast::modifier::Keyword]) -> &[crate::com::github::javaparser::ast::modifier::Keyword];
	fn array_contains(&self, items: &[java::lang::Object], search_item: &java::lang::Object) -> bool;
	fn validate_at_most_one_of<T: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers+crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange>(&self, t: T, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]);
}

pub struct ModifierValidator {
	base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator,
	interface_with_nothing_special: &[crate::com::github::javaparser::ast::modifier::Keyword],
	interface_with_static_and_default: &[crate::com::github::javaparser::ast::modifier::Keyword],
	interface_with_static_and_default_and_private: &[crate::com::github::javaparser::ast::modifier::Keyword],
	has_strictfp: bool,
	has_default_and_static_interface_methods: bool,
	has_private_interface_methods: bool,
}

impl crate::com::github::javaparser::ast::visitor::void_visitor_adapter::VoidVisitorAdapter for ModifierValidator {
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
	fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_interface() {
			self.validate_interface_modifiers(n, reporter);
		} else {
			self.validate_class_modifiers(n, reporter);
		}
		self.base.visit(n, reporter);
	}
}

impl crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator for ModifierValidator {
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) { node.accept(self, problem_reporter) }
}

impl crate::com::github::javaparser::ast::validator::language_level_validations::chunks::modifier_validator::ModifierValidator for ModifierValidator {
	fn validate_class_modifiers(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_top_level_type() {
			self.validate_modifiers(n, reporter, Keyword::Public, Keyword::Abstract, Keyword::Final, Keyword::Strictfp, Keyword::Sealed, Keyword::NonSealed);
		} else if n.is_nested_type() {
			self.validate_modifiers(n, reporter, Keyword::Public, Keyword::Protected, Keyword::Private, Keyword::Abstract, Keyword::Static, Keyword::Final, Keyword::Strictfp, Keyword::Sealed, Keyword::NonSealed);
		} else if n.is_local_class_declaration() {
			self.validate_modifiers(n, reporter, Keyword::Abstract, Keyword::Final, Keyword::Strictfp, Keyword::Sealed, Keyword::NonSealed);
		}
	}
	fn validate_interface_modifiers(&self, n: &crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if n.is_top_level_type() {
			self.validate_modifiers(n, reporter, Keyword::Public, Keyword::Abstract, Keyword::Strictfp, Keyword::Sealed, Keyword::NonSealed);
		} else if n.is_nested_type() {
			self.validate_modifiers(n, reporter, Keyword::Public, Keyword::Protected, Keyword::Private, Keyword::Abstract, Keyword::Static, Keyword::Strictfp, Keyword::Sealed, Keyword::NonSealed);
		}
	}
	fn validate_modifiers<T: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers+crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange>(&self, n: T, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter, allowed_modifiers: &mut [crate::com::github::javaparser::ast::modifier::Keyword]) {
		self.validate_at_most_one_of(n, reporter, Keyword::Public, Keyword::Protected, Keyword::Private);
		self.validate_at_most_one_of(n, reporter, Keyword::Final, Keyword::Abstract);
		if self.has_strictfp {
			self.validate_at_most_one_of(n, reporter, Keyword::Native, Keyword::Strictfp);
		} else {
			allowed_modifiers = self.remove_modifier_from_array(Keyword::Strictfp, allowed_modifiers);
		}
		for m in n.get_modifiers() {
			if !self.array_contains(allowed_modifiers, &m.get_keyword()) {
				reporter.report(n, "'%s' is not allowed here.", &m.get_keyword().as_string());
			}
		}
	}
	fn remove_modifier_from_array(&self, m: &crate::com::github::javaparser::ast::modifier::Keyword, allowed_modifiers: &mut [crate::com::github::javaparser::ast::modifier::Keyword]) -> &[crate::com::github::javaparser::ast::modifier::Keyword] {
		/* final */ let new_modifiers: List = ArrayList::new(&java::util::Arrays::asList(allowed_modifiers));
		new_modifiers.remove(m);
		allowed_modifiers = new_modifiers.toArray(&[None; 0]);
		return allowed_modifiers;
	}
	fn array_contains(&self, items: &[java::lang::Object], search_item: &java::lang::Object) -> bool {
		for o in items {
			if o == search_item {
				return true;
			}
		}
		return false;
	}
	fn validate_at_most_one_of<T: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers+crate::com::github::javaparser::ast::node_types::node_with_token_range::NodeWithTokenRange>(&self, t: T, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) {
		let found_modifiers: List = ArrayList::new();
		for m in modifiers {
			if t.has_modifier(m) {
				found_modifiers.add(m);
			}
		}
		if found_modifiers.size() > 1 {
			let builder: SeparatedItemStringBuilder = SeparatedItemStringBuilder::new("Can have only one of '", "', '", "'.");
			for m in found_modifiers {
				builder.append(&m.as_string());
			}
			reporter.report(t, &builder.to_string());
		}
	}
}

impl ModifierValidator {
	pub fn new(has_strictfp: bool, has_default_and_static_interface_methods: bool, has_private_interface_methods: bool) -> crate::com::github::javaparser::ast::validator::language_level_validations::chunks::modifier_validator::ModifierValidator {
		let mut self_ = ModifierValidator {
			base: crate::com::github::javaparser::ast::validator::visitor_validator::VisitorValidator::new(),
			interface_with_nothing_special: &[Keyword::Public, Keyword::Protected, Keyword::Abstract, Keyword::Final, Keyword::Synchronized, Keyword::Native, Keyword::Strictfp],
			interface_with_static_and_default: &[Keyword::Public, Keyword::Protected, Keyword::Abstract, Keyword::Static, Keyword::Final, Keyword::Synchronized, Keyword::Native, Keyword::Strictfp, Keyword::Default],
			interface_with_static_and_default_and_private: &[Keyword::Public, Keyword::Protected, Keyword::Private, Keyword::Abstract, Keyword::Static, Keyword::Final, Keyword::Synchronized, Keyword::Native, Keyword::Strictfp, Keyword::Default],
			has_strictfp: false,
			has_default_and_static_interface_methods: false,
			has_private_interface_methods: false,
		};

		self_.hasStrictfp = has_strictfp;
		self_.hasDefaultAndStaticInterfaceMethods = has_default_and_static_interface_methods;
		self_.hasPrivateInterfaceMethods = has_private_interface_methods;
		self_
	}
}

impl crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor for ModifierValidator {}

impl crate::com::github::javaparser::ast::validator::validator::Validator for ModifierValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for ModifierValidator {}

impl java::util::function::BiConsumer for ModifierValidator {}