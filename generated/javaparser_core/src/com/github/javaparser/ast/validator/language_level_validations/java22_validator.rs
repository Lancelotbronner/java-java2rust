use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::body::Parameter;
use crate::com::github::javaparser::ast::body::VariableDeclarator;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::stmt::CatchClause;
use crate::com::github::javaparser::ast::stmt::ForStmt;
use crate::com::github::javaparser::ast::stmt::SwitchEntry;
use crate::com::github::javaparser::ast::validator::ProblemReporter;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::Validator;
use crate::com::github::javaparser::resolution::Navigator;
use java::util::List;
use java::util::stream::Collectors;

/// This validator validates according to Java 22 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/22/">https://openjdk.java.net/projects/jdk/22/</a>
pub trait Java22Validator {
	fn report_no_parent(&self, node: &crate::com::github::javaparser::ast::node::Node, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) -> bool;
}

pub struct Java22Validator {
	modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_assert_keyword: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_assert_identifer: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_inner_classes: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_reflection: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_generics: crate::com::github::javaparser::ast::validator::validator::Validator,
	try_without_resources: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
	no_annotations: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_enums: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_varargs: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_for_each: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_static_imports: crate::com::github::javaparser::ast::validator::validator::Validator,
	only_one_label_in_switch_case: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_yield: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_binary_integer_literals: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_underscores_in_integer_literals: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_multi_catch: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_lambdas: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_modules: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_switch_expressions: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_pattern_matching_instance_of: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_text_block_literal: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_record_declaration: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_sealed_classes: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_permits_list_in_classes: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_switch_null_default: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_switch_patterns: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_multi_pattern_case_labels: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_record_patterns: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_module_imports: crate::com::github::javaparser::ast::validator::validator::Validator,
	explicit_constructor_invocation_must_be_first_statement: crate::com::github::javaparser::ast::validator::validator::Validator,
	inner_classes: crate::com::github::javaparser::ast::validator::validator::Validator,
	modifiers_without_default_and_static_interface_methods_and_private_interface_methods: crate::com::github::javaparser::ast::validator::validator::Validator,
	strictfp_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	sealed_not_allowed_as_identifier: crate::com::github::javaparser::ast::validator::validator::Validator,
	permits_not_allowed_as_identifier: crate::com::github::javaparser::ast::validator::validator::Validator,
	unnamed_var_only_where_allowed_by_jep456: crate::com::github::javaparser::ast::validator::validator::Validator,
	match_all_pattern_not_top_level: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_named_vars_in_multi_pattern_case: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl crate::com::github::javaparser::ast::validator::validators::Validators for Java22Validator {
	fn get_validators(&self)nullnull
	fn remove(&self, validator: null)nullnull
	fn replace(&self, old_validator: null, new_validator: null)nullnull
	fn add(&self, new_validator: null)nullnull
	fn accept(&self, node: null, problem_reporter: null)nullnull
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
		if expr instanceof TypePatternExpr {
			return !(expr as TypePatternExpr).get_name().get_identifier().equals("_");
		}
		if expr instanceof RecordPatternExpr {
			return (expr as RecordPatternExpr).get_pattern_list().stream().anyMatch(Java22Validator::declaresNamedPatternVar);
		}
		return false;
	}

	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java22_validator::Java22Validator {
		super();
		self.remove(underscore_keyword_validator)?;
		self.remove(no_multi_pattern_case_labels)?;
		self.add(self.unnamed_var_only_where_allowed_by_jep456);
		self.add(self.match_all_pattern_not_top_level);
		self.add(self.no_named_vars_in_multi_pattern_case);
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java22Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java22Validator {}

impl java::util::function::BiConsumer for Java22Validator {}