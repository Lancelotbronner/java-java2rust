use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::NodeList;
use crate::com::github::javaparser::ast::expr::VariableDeclarationExpr;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::stmt::ForEachStmt;
use crate::com::github::javaparser::ast::type::PrimitiveType;
use crate::com::github::javaparser::ast::type::Type;
use crate::com::github::javaparser::ast::validator::ReservedKeywordValidator;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::TreeVisitorValidator;
use crate::com::github::javaparser::ast::validator::Validator;
use java::util::Optional;

/// This validator validates according to Java 5 syntax rules.
pub struct Java5Validator {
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
	generics_without_diamond_operator: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_primitive_generic_arguments: crate::com::github::javaparser::ast::validator::validator::Validator,
	for_each_stmt: crate::com::github::javaparser::ast::validator::validator::Validator,
	enum_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java5Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java5_validator::Java5Validator {
		super();
		self.replace(no_generics, self.generics_without_diamond_operator);
		self.add(self.no_primitive_generic_arguments);
		self.add(self.enum_not_allowed);
		self.add(self.for_each_stmt);
		// TODO validate annotations on classes, fields and methods but nowhere else
		// The following is probably too simple.
		self.remove(no_annotations)?;
		self.remove(no_enums)?;
		self.remove(no_varargs)?;
		self.remove(no_for_each)?;
		self.remove(no_static_imports)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java5Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java5Validator {}

impl java::util::function::BiConsumer for Java5Validator {}