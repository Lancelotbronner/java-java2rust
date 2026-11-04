use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::stmt::LocalClassDeclarationStmt;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::Validator;

/// This validator validates according to Java 1.1 syntax rules.
pub struct Java1_1Validator {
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
}

impl Java1_1Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_1_validator::Java1_1Validator {
		super();
		self.replace(no_inner_classes, self.inner_classes);
		self.remove(no_reflection)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java1_1Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_1Validator {}

impl java::util::function::BiConsumer for Java1_1Validator {}