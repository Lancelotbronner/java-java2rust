use crate::com::github::javaparser::ast::stmt::TryStmt;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::ModifierValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::UnderscoreKeywordValidator;

/// This validator validates according to Java 9 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk9/">https://openjdk.java.net/projects/jdk9/</a>
pub struct Java9Validator {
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
	modifiers_without_private_interface_methods: com::github::javaparser::ast::validator::validator::Validator,
	default_methods_in_interface: com::github::javaparser::ast::validator::validator::Validator,
	underscore_keyword_validator: com::github::javaparser::ast::validator::validator::Validator,
	modifiers: com::github::javaparser::ast::validator::validator::Validator,
	try_with_resources: com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
}

impl Java9Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> com::github::javaparser::ast::validator::language_level_validations::java9_validator::Java9Validator {
		super();
		// Released Language Features
		/* 
	         * Note there is no validator that validates that "var" is not used in Java 9 and lower, since
	         * the parser will never create a VarType node (that is done by the Java 10 post-processor).
	         * You can add the node by hand, but that is obscure enough to ignore.
	         */ 
		self.add(self.underscore_keyword_validator);
		self.remove(no_modules)?;
		self.replace(modifiers_without_private_interface_methods, self.modifiers);
		self.replace(try_with_limited_resources, self.try_with_resources);
	}
}

impl com::github::javaparser::ast::validator::validator::Validator for Java9Validator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java9Validator {}

impl /* Java */ java::util::function::BiConsumer /**/ for Java9Validator {}