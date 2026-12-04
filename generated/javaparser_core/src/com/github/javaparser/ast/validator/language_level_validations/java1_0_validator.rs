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
	modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods: crate::com::github::javaparser::ast::validator::validator::Validator = ModifierValidator::new(false, false, false),
	no_assert_keyword: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<AssertStmt>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("'assert' keyword is not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java14))),
	no_assert_identifer: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node, reporter| {
	if java::lang::instance_of::<NodeWithIdentifier>(node) && (node as NodeWithIdentifier).get_identifier().equals("assert") {
		reporter.report(node, UpgradeJavaMessage::new("'assert' identifier is not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java14, false));
	}
}),
	no_inner_classes: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n| !n.is_top_level_type(), |n, reporter| reporter.report(n, UpgradeJavaMessage::new("inner classes or interfaces are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java11))),
	no_reflection: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ClassExpr>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Reflection is not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java11))),
	no_generics: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node, reporter| {
	if java::lang::instance_of::<NodeWithTypeArguments>(node) {
		if (node as NodeWithTypeArguments<? extends Node>).get_type_arguments().isPresent() {
			reporter.report(node, UpgradeJavaMessage::new("Generics are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java5));
		}
	}
	if java::lang::instance_of::<NodeWithTypeParameters>(node) {
		if (node as NodeWithTypeParameters<? extends Node>).get_type_parameters().is_non_empty() {
			reporter.report(node, UpgradeJavaMessage::new("Generics are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java5));
		}
	}
}),
	try_without_resources: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator = SingleNodeTypeValidator::new(java::lang::class_of::<TryStmt>(), |n, reporter| {
	if n.get_catch_clauses().is_empty() && !n.get_finally_block().is_present() {
		reporter.report(n, UpgradeJavaMessage::new("Try has no finally and no catch.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java7));
	}
	if n.get_resources().is_non_empty() {
		reporter.report(n, UpgradeJavaMessage::new("Catch with resource is not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java7));
	}
}),
	no_annotations: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node, reporter| {
	if java::lang::instance_of::<AnnotationExpr>(node) || java::lang::instance_of::<AnnotationDeclaration>(node) {
		reporter.report(node, UpgradeJavaMessage::new("Annotations are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java5));
	}
}),
	no_enums: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<EnumDeclaration>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Enumerations are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java5))),
	no_varargs: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<Parameter>(), Parameter::isVarArgs, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Varargs are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java5))),
	no_for_each: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ForEachStmt>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("For-each loops are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java5))),
	no_static_imports: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ImportDeclaration>(), ImportDeclaration::isStatic, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Static imports are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java5))),
	only_one_label_in_switch_case: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<SwitchEntry>(), |n| n.get_labels().size() > 1, |n, reporter| reporter.report(&n.get_labels().get_parent_node().get(), UpgradeJavaMessage::new("Only one label allowed in a switch-case.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java7))),
	no_yield: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<YieldStmt>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Only labels allowed in break statements.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java13))),
	no_binary_integer_literals: crate::com::github::javaparser::ast::validator::validator::Validator = NoBinaryIntegerLiteralsValidator::new(),
	no_underscores_in_integer_literals: crate::com::github::javaparser::ast::validator::validator::Validator = NoUnderscoresInIntegerLiteralsValidator::new(),
	no_multi_catch: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<UnionType>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Multi-catch is not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java7))),
	no_lambdas: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<LambdaExpr>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Lambdas are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java8))),
	no_modules: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ModuleDeclaration>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Modules are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java9))),
	no_switch_expressions: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<SwitchExpr>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Switch expressions are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java12))),
	no_pattern_matching_instance_of: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<InstanceOfExpr>(), |n| n.get_pattern().is_present(), |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Use of patterns with instanceof is not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java14))),
	no_text_block_literal: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<TextBlockLiteralExpr>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Text Block Literals are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java15))),
	no_record_declaration: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<RecordDeclaration>(), |n| true, |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Record Declarations are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java14))),
	no_sealed_classes: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n| n.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Sealed) || n.has_modifier(crate::com::github::javaparser::ast::modifier::Keyword::NonSealed), |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Sealed classes are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java15))),
	no_permits_list_in_classes: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n| n.get_permitted_types().is_non_empty(), |n, reporter| reporter.report(n, UpgradeJavaMessage::new("Permitted sub-classes are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java17))),
	no_switch_null_default: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<SwitchEntry>(), |n, reporter| {
	if n.get_labels().is_non_empty() && n.is_default() {
		reporter.report(n, UpgradeJavaMessage::new("Switch case null, default not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java21));
	}
}),
	no_switch_patterns: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<SwitchEntry>(), |n, reporter| {
	if n.get_guard().is_present() || n.get_labels().stream().any_match(|expr| expr.is_component_pattern_expr()) {
		reporter.report(n, UpgradeJavaMessage::new("Switch patterns not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java21));
	}
}),
	no_multi_pattern_case_labels: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<SwitchEntry>(), |n, reporter| {
	let pattern_count: i64 = n.get_labels().stream().filter(Expression::isComponentPatternExpr).count();
	if pattern_count > 1 {
		reporter.report(n, UpgradeJavaMessage::new("Multiple patterns in case labels not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java22));
	}
}),
	no_record_patterns: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node, reporter| {
	if java::lang::instance_of::<RecordPatternExpr>(node) {
		reporter.report(node, UpgradeJavaMessage::new("Record patterns are not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java21));
	}
}),
	no_module_imports: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node, reporter| {
	if java::lang::instance_of::<ImportDeclaration>(node) && (node as ImportDeclaration).is_module() {
		reporter.report(node, UpgradeJavaMessage::new("Module imports are not supported", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java25));
	}
}),
	explicit_constructor_invocation_must_be_first_statement: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node: &Node, reporter: &ProblemReporter| {
	// be the case for code snippets being parsed.
	if java::lang::instance_of::<ExplicitConstructorInvocationStmt>(node) && node.get_parent_node().isPresent() {
		let parent: Node = node.get_parent_node().get();
		if java::lang::instance_of::<BlockStmt>(parent) && (parent as BlockStmt).get_statements().index_of(node) > 0 {
			reporter.report(node, UpgradeJavaMessage::new("Flexible constructor bodies are not supported", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java25));
		}
	}
}),
}

impl Java1_0Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_0_validator::Java1_0Validator {
		let mut self_ = Java1_0Validator {
			base: Validators::new(CommonValidators::new()),
			..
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