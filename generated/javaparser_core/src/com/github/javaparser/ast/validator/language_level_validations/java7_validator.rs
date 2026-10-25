use crate::com::github::javaparser::ast::expr::Expression;
use crate::com::github::javaparser::ast::stmt::TryStmt;
use crate::com::github::javaparser::ast::type::UnionType;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;

/// This validator validates according to Java 7 syntax rules.
pub struct Java7Validator {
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
	generics_without_diamond_operator: com::github::javaparser::ast::validator::validator::Validator,
	no_primitive_generic_arguments: com::github::javaparser::ast::validator::validator::Validator,
	for_each_stmt: com::github::javaparser::ast::validator::validator::Validator,
	enum_not_allowed: com::github::javaparser::ast::validator::validator::Validator,
	try_with_limited_resources: com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
	multi_catch: com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
}

impl Java7Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> com::github::javaparser::ast::validator::language_level_validations::java7_validator::Java7Validator {
		super();
		self.remove(generics_without_diamond_operator)?;
		self.replace(try_without_resources, self.try_with_limited_resources);
		self.remove(no_binary_integer_literals)?;
		self.remove(no_underscores_in_integer_literals)?;
		self.replace(no_multi_catch, self.multi_catch);
	}
}

impl com::github::javaparser::ast::validator::validator::Validator for Java7Validator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java7Validator {}

impl /* Java */ java::util::function::BiConsumer /**/ for Java7Validator {}