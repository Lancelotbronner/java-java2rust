use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
use crate::com::github::javaparser::ast::node_types::node_with_identifier::NodeWithIdentifier;
use crate::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::node_types::node_with_type_parameters::NodeWithTypeParameters;
use crate::com::github::javaparser::ast::stmt;
use crate::com::github::javaparser::ast::r#type::union_type::UnionType;
use crate::com::github::javaparser::ast::validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::common_validators::CommonValidators;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::modifier_validator::ModifierValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_binary_integer_literals_validator::NoBinaryIntegerLiteralsValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::no_underscores_in_integer_literals_validator::NoUnderscoresInIntegerLiteralsValidator;

/// This validator validates according to Java 1.0 syntax rules.
pub struct Java1_0Validator {
	base: crate::com::github::javaparser::ast::validator::validators::Validators,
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
}

impl Java1_0Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_0_validator::Java1_0Validator {
		let mut self_ = Java1_0Validator {
			base: Validators::new(CommonValidators::new()),
			modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods: null,
			no_assert_keyword: null,
			no_assert_identifer: null,
			no_inner_classes: null,
			no_reflection: null,
			no_generics: null,
			try_without_resources: null,
			no_annotations: null,
			no_enums: null,
			no_varargs: null,
			no_for_each: null,
			no_static_imports: null,
			only_one_label_in_switch_case: null,
			no_yield: null,
			no_binary_integer_literals: null,
			no_underscores_in_integer_literals: null,
			no_multi_catch: null,
			no_lambdas: null,
			no_modules: null,
			no_switch_expressions: null,
			no_pattern_matching_instance_of: null,
			no_text_block_literal: null,
			no_record_declaration: null,
			no_sealed_classes: null,
			no_permits_list_in_classes: null,
			no_switch_null_default: null,
			no_switch_patterns: null,
			no_multi_pattern_case_labels: null,
			no_record_patterns: null,
			no_module_imports: null,
			explicit_constructor_invocation_must_be_first_statement: null,
		};

		self_.add(self_.modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods);
		self_.add(self_.no_assert_keyword);
		self_.add(self_.no_inner_classes);
		self_.add(self_.no_reflection);
		self_.add(self_.no_generics);
		self_.add(self_.try_without_resources);
		self_.add(self_.no_annotations);
		self_.add(self_.no_enums);
		self_.add(self_.no_varargs);
		self_.add(self_.no_for_each);
		self_.add(self_.no_static_imports);
		self_.add(self_.no_yield);
		self_.add(self_.only_one_label_in_switch_case);
		self_.add(self_.no_binary_integer_literals);
		self_.add(self_.no_underscores_in_integer_literals);
		self_.add(self_.no_multi_catch);
		self_.add(self_.no_lambdas);
		self_.add(self_.no_modules);
		self_.add(self_.no_switch_expressions);
		self_.add(self_.no_pattern_matching_instance_of);
		self_.add(self_.no_text_block_literal);
		self_.add(self_.no_record_declaration);
		self_.add(self_.no_sealed_classes);
		self_.add(self_.no_permits_list_in_classes);
		self_.add(self_.no_switch_null_default);
		self_.add(self_.no_switch_patterns);
		self_.add(self_.no_multi_pattern_case_labels);
		self_.add(self_.no_record_patterns);
		self_.add(self_.no_module_imports);
		self_.add(self_.explicit_constructor_invocation_must_be_first_statement);
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java1_0Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_0Validator {}

impl java::util::function::BiConsumer for Java1_0Validator {}