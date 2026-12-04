use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::stmt::catch_clause::CatchClause;
use crate::com::github::javaparser::ast::stmt::for_stmt::ForStmt;
use crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use crate::com::github::javaparser::resolution::navigator::Navigator;
use java::util::List;
use java::util::stream::Collectors;

/// This validator validates according to Java 22 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/22/">https://openjdk.java.net/projects/jdk/22/</a>
pub trait Java22Validator {
	fn report_no_parent(&self, node: &crate::com::github::javaparser::ast::node::Node, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) -> bool;
}

pub struct Java22Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java21_validator::Java21Validator,
	unnamed_var_only_where_allowed_by_jep456: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<SimpleName>(), |name, reporter| {
	if !name.get_identifier().equals("_") {
		return;
	}
	if report_no_parent(name, reporter) {
		return;
	}
	let parent_node: Node = name.get_parent_node().get();
	if java::lang::instance_of::<VariableDeclarator>(parent_node) || java::lang::instance_of::<TypePatternExpr>(parent_node) {
		return;
	}
	if java::lang::instance_of::<Parameter>(parent_node) {
		let parameter: Parameter = parent_node as Parameter;
		if report_no_parent(parameter, reporter) {
			return;
		}
		let grand_parent: Node = parameter.get_parent_node().get();
		if java::lang::instance_of::<CatchClause>(grand_parent) || java::lang::instance_of::<LambdaExpr>(grand_parent) {
			return;
		}
	}
	let r0 = 'try0: {
		let enclosing_for: ForStmt = Navigator::demand_parent_node(name, |ancestor| java::lang::instance_of::<ForStmt>(ancestor)) as ForStmt;
		if enclosing_for.get_compare().isPresent() && enclosing_for.get_compare().get().contains_within_range(name) {
			// In a for compare, so now check that it's the LHS of an assignment
			let enclosing_assign: AssignExpr = Navigator::demand_parent_node(name, |ancestor| java::lang::instance_of::<AssignExpr>(ancestor)) as AssignExpr;
			if enclosing_assign.get_target().contains_within_range(name) {
				return;
			}
		}
		break 'try0 Ok(());
	};
	match r0 {
		Err(e) if java::lang::instance_of::<IllegalStateException>(e) => {// Didn't find a ForStmt ancestor, so the "_" identifier should not be allowed here.
		},
		Err(_) => (),
		Ok(_) => (),
	}
	reporter.report(name, "Unnamed variables only supported in cases described by JEP456");
}),
	match_all_pattern_not_top_level: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<MatchAllPatternExpr>(), |pattern_expr, reporter| {
	if !pattern_expr.get_parent_node().is_present() || !(java::lang::instance_of::<PatternExpr>(pattern_expr.get_parent_node().get())) {
		reporter.report(pattern_expr, "MatchAllPatternExpr cannot be used as a top-level pattern");
	}
}),
	no_named_vars_in_multi_pattern_case: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<SwitchEntry>(), |n, reporter| {
	let pattern_labels: List = n.get_labels().stream().filter(Expression::isComponentPatternExpr).collect(&Collectors::toList());
	if pattern_labels.size() > 1 {
		pattern_labels.stream().filter(Java22Validator::declaresNamedPatternVar).forEach(|label| reporter.report(label, "Multiple patterns in case labels may not declare any pattern variables."));
	}
}),
}

impl crate::com::github::javaparser::ast::validator::validators::Validators for Java22Validator {
	fn get_validators(&self) -> java::util::List { self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.validators }
	fn remove(&self, validator: &crate::com::github::javaparser::ast::validator::validator::Validator) -> crate::com::github::javaparser::ast::validator::validators::Validators {
		if !self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.validators.remove(validator) {
			return Err(AssertionError::new("Trying to remove a validator that isn't there."));
		}
		return self;
	}
	fn replace(&self, old_validator: &crate::com::github::javaparser::ast::validator::validator::Validator, new_validator: &crate::com::github::javaparser::ast::validator::validator::Validator) -> crate::com::github::javaparser::ast::validator::validators::Validators {
		self.remove(old_validator)?;
		self.add(new_validator);
		return self;
	}
	fn add(&self, new_validator: &crate::com::github::javaparser::ast::validator::validator::Validator) -> crate::com::github::javaparser::ast::validator::validators::Validators {
		self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.validators.add(new_validator);
		return self;
	}
	fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) { self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.validators.forEach(|v| v.accept(node, problem_reporter)) }
}

impl crate::com::github::javaparser::ast::validator::language_level_validations::java22_validator::Java22Validator for Java22Validator {
	fn report_no_parent(&self, node: &crate::com::github::javaparser::ast::node::Node, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) -> bool {
		if node.get_parent_node().isPresent() {
			return false;
		}
		let class_name: String = node.getClass().getCanonicalName();
		reporter.report(node, "Node of type " + class_name + " must have an AST parent");
		return true;
	}
}

impl Java22Validator {
	fn declares_named_pattern_var(expr: &crate::com::github::javaparser::ast::expr::expression::Expression) -> bool {
		if java::lang::instance_of::<TypePatternExpr>(expr) {
			return !(expr as TypePatternExpr).get_name().get_identifier().equals("_");
		}
		if java::lang::instance_of::<RecordPatternExpr>(expr) {
			return (expr as RecordPatternExpr).get_pattern_list().stream().anyMatch(Java22Validator::declaresNamedPatternVar);
		}
		return false;
	}

	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java22_validator::Java22Validator {
		let mut self_ = Java22Validator {
			base: Java21Validator::new(),
			..
		};

		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.underscore_keyword_validator)?;
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_multi_pattern_case_labels)?;
		self_.add(self_.unnamed_var_only_where_allowed_by_jep456);
		self_.add(self_.match_all_pattern_not_top_level);
		self_.add(self_.no_named_vars_in_multi_pattern_case);
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java22Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java22Validator {}

impl java::util::function::BiConsumer for Java22Validator {}