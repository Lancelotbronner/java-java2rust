/// Validator for Java 24 language features.
/// Java 24 does not introduce new syntax changes that affect parsing,
/// so this validator simply extends Java 23.
pub struct Java24Validator {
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

impl Java24Validator {
	pub fn new() -> com::github::javaparser::ast::validator::language_level_validations::java24_validator::Java24Validator {
		super();
	}
}

impl com::github::javaparser::ast::validator::validator::Validator for Java24Validator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java24Validator {}

impl /* Java */ java::util::function::BiConsumer /**/ for Java24Validator {}