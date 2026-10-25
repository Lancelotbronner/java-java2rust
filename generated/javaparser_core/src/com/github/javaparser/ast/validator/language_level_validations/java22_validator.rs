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
	fn report_no_parent(&self, node: &com::github::javaparser::ast::node::Node, reporter: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) -> bool;
}

pub struct Java22Validator {
	modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods: com::github::javaparser::ast::validator::validator::Validator,
	no_assert_keyword: com::github::javaparser::ast::validator::validator::Validator,
	no_assert_identifer: com::github::javaparser::ast::validator::validator::Validator,
	no_inner_classes: com::github::javaparser::ast::validator::validator::Validator,
	no_reflection: com::github::javaparser::ast::validator::validator::Validator,
	no_generics: com::github::javaparser::ast::validator::validator::Validator,
	try_without_resources: com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
	no_annotations: com::github::javaparser::ast::validator::validator::Validator,
	no_enums: com::github::javaparser::ast::validator::validator::Validator,
	no_varargs: com::github::javaparser::ast::validator::validator::Validator,
	no_for_each: com::github::javaparser::ast::validator::validator::Validator,
	no_static_imports: com::github::javaparser::ast::validator::validator::Validator,
	only_one_label_in_switch_case: com::github::javaparser::ast::validator::validator::Validator,
	no_yield: com::github::javaparser::ast::validator::validator::Validator,
	no_binary_integer_literals: com::github::javaparser::ast::validator::validator::Validator,
	no_underscores_in_integer_literals: com::github::javaparser::ast::validator::validator::Validator,
	no_multi_catch: com::github::javaparser::ast::validator::validator::Validator,
	no_lambdas: com::github::javaparser::ast::validator::validator::Validator,
	no_modules: com::github::javaparser::ast::validator::validator::Validator,
	no_switch_expressions: com::github::javaparser::ast::validator::validator::Validator,
	no_pattern_matching_instance_of: com::github::javaparser::ast::validator::validator::Validator,
	no_text_block_literal: com::github::javaparser::ast::validator::validator::Validator,
	no_record_declaration: com::github::javaparser::ast::validator::validator::Validator,
	no_sealed_classes: com::github::javaparser::ast::validator::validator::Validator,
	no_permits_list_in_classes: com::github::javaparser::ast::validator::validator::Validator,
	no_switch_null_default: com::github::javaparser::ast::validator::validator::Validator,
	no_switch_patterns: com::github::javaparser::ast::validator::validator::Validator,
	no_multi_pattern_case_labels: com::github::javaparser::ast::validator::validator::Validator,
	no_record_patterns: com::github::javaparser::ast::validator::validator::Validator,
	no_module_imports: com::github::javaparser::ast::validator::validator::Validator,
	explicit_constructor_invocation_must_be_first_statement: com::github::javaparser::ast::validator::validator::Validator,
	inner_classes: com::github::javaparser::ast::validator::validator::Validator,
	modifiers_without_default_and_static_interface_methods_and_private_interface_methods: com::github::javaparser::ast::validator::validator::Validator,
	strictfp_not_allowed: com::github::javaparser::ast::validator::validator::Validator,
	var_only_on_local_variable_definition_and_for_and_try: com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: com::github::javaparser::ast::validator::validator::Validator,
	sealed_not_allowed_as_identifier: com::github::javaparser::ast::validator::validator::Validator,
	permits_not_allowed_as_identifier: com::github::javaparser::ast::validator::validator::Validator,
	unnamed_var_only_where_allowed_by_jep456: com::github::javaparser::ast::validator::validator::Validator,
	match_all_pattern_not_top_level: com::github::javaparser::ast::validator::validator::Validator,
	no_named_vars_in_multi_pattern_case: com::github::javaparser::ast::validator::validator::Validator,
}

impl com::github::javaparser::ast::validator::validators::Validators for Java22Validator {
	fn get_validators(&self)nullnull
	fn remove(&self, validator: null)nullnull
	fn replace(&self, old_validator: null, new_validator: null)nullnull
	fn add(&self, new_validator: null)nullnull
	fn accept(&self, node: null, problem_reporter: null)nullnull
}

impl com::github::javaparser::ast::validator::language_level_validations::java22_validator::Java22Validator for Java22Validator {
	fn report_no_parent(&self, node: &com::github::javaparser::ast::node::Node, reporter: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) -> bool {
		if node.get_parent_node().isPresent() {
			return false;
		}
		let class_name: String = node.getClass().getCanonicalName();
		reporter.report(node, format!("Node of type {class_name} must have an AST parent"));
		return true;
	}
}

impl Java22Validator {
	fn declares_named_pattern_var(expr: &com::github::javaparser::ast::expr::expression::Expression) -> bool {
		if expr instanceof TypePatternExpr {
			return !(expr as TypePatternExpr).get_name().get_identifier().equals("_");
		}
		if expr instanceof RecordPatternExpr {
			return (expr as RecordPatternExpr).get_pattern_list().stream().anyMatch(Java22Validator::declaresNamedPatternVar);
		}
		return false;
	}

	pub fn new() /* thrown(java.lang.AssertionError) */ -> com::github::javaparser::ast::validator::language_level_validations::java22_validator::Java22Validator {
		super();
		self.remove(underscore_keyword_validator)?;
		self.remove(no_multi_pattern_case_labels)?;
		self.add(self.unnamed_var_only_where_allowed_by_jep456);
		self.add(self.match_all_pattern_not_top_level);
		self.add(self.no_named_vars_in_multi_pattern_case);
	}
}

impl com::github::javaparser::ast::validator::validator::Validator for Java22Validator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java22Validator {}

impl /* Java */ java::util::function::BiConsumer /**/ for Java22Validator {}