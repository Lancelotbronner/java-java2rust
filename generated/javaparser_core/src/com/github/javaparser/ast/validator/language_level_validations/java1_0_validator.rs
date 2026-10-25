use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::ast::ImportDeclaration;
use crate::com::github::javaparser::ast::Modifier;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::modules::ModuleDeclaration;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithIdentifier;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithTypeParameters;
use crate::com::github::javaparser::ast::stmt;
use crate::com::github::javaparser::ast::type::UnionType;
use crate::com::github::javaparser::ast::validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::CommonValidators;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::ModifierValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::NoBinaryIntegerLiteralsValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::NoUnderscoresInIntegerLiteralsValidator;

/// This validator validates according to Java 1.0 syntax rules.
pub struct Java1_0Validator {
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
}

impl Java1_0Validator {
	pub fn new() -> com::github::javaparser::ast::validator::language_level_validations::java1_0_validator::Java1_0Validator {
		super(CommonValidators::new());
		self.add(self.modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods);
		self.add(self.no_assert_keyword);
		self.add(self.no_inner_classes);
		self.add(self.no_reflection);
		self.add(self.no_generics);
		self.add(self.try_without_resources);
		self.add(self.no_annotations);
		self.add(self.no_enums);
		self.add(self.no_varargs);
		self.add(self.no_for_each);
		self.add(self.no_static_imports);
		self.add(self.no_yield);
		self.add(self.only_one_label_in_switch_case);
		self.add(self.no_binary_integer_literals);
		self.add(self.no_underscores_in_integer_literals);
		self.add(self.no_multi_catch);
		self.add(self.no_lambdas);
		self.add(self.no_modules);
		self.add(self.no_switch_expressions);
		self.add(self.no_pattern_matching_instance_of);
		self.add(self.no_text_block_literal);
		self.add(self.no_record_declaration);
		self.add(self.no_sealed_classes);
		self.add(self.no_permits_list_in_classes);
		self.add(self.no_switch_null_default);
		self.add(self.no_switch_patterns);
		self.add(self.no_multi_pattern_case_labels);
		self.add(self.no_record_patterns);
		self.add(self.no_module_imports);
		self.add(self.explicit_constructor_invocation_must_be_first_statement);
	}
}

impl com::github::javaparser::ast::validator::validator::Validator for Java1_0Validator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_0Validator {}

impl /* Java */ java::util::function::BiConsumer /**/ for Java1_0Validator {}