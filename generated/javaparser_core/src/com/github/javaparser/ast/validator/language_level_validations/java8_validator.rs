use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::modifier_validator::ModifierValidator;

/// This validator validates according to Java 8 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk8/">https://openjdk.java.net/projects/jdk8/</a>
/// @see <a href="https://openjdk.java.net/projects/jdk8/features">https://openjdk.java.net/projects/jdk8/features</a>
pub struct Java8Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java7_validator::Java7Validator,
	modifiers_without_private_interface_methods: crate::com::github::javaparser::ast::validator::validator::Validator = ModifierValidator::new(true, true, false),
	default_methods_in_interface: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n, reporter| {
	if n.is_interface() {
		n.get_methods().for_each(|m| {
			if m.is_default() && !m.get_body().is_present() {
				reporter.report(m, "'default' methods must have a body.");
			}
		});
	}
}),
}

impl Java8Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java8_validator::Java8Validator {
		let mut self_ = Java8Validator {
			base: Java7Validator::new(),
			..
		};

		self_.replace(self_.base.base.base.base.base.base.modifiers_without_default_and_static_interface_methods_and_private_interface_methods, self_.modifiers_without_private_interface_methods);
		self_.add(self_.default_methods_in_interface);
		self_.remove(self_.base.base.base.base.base.base.base.base.no_lambdas)?;
	// TODO validate more annotation locations http://openjdk.java.net/jeps/104
	// TODO validate repeating annotations http://openjdk.java.net/jeps/120
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java8Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java8Validator {}

impl java::util::function::BiConsumer for Java8Validator {}