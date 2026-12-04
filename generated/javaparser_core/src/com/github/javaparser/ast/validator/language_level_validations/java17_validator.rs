use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::validator::simple_validator::SimpleValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;

/// This validator validates according to Java 17 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/17/">https://openjdk.java.net/projects/jdk/17/</a>
pub struct Java17Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java16_validator::Java16Validator,
	sealed_not_allowed_as_identifier: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n| n.get_name().get_identifier().equals("sealed"), |n, reporter| reporter.report(n, UpgradeJavaMessage::new("'sealed' identifier is not authorised in this context.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java17))),
	permits_not_allowed_as_identifier: crate::com::github::javaparser::ast::validator::validator::Validator = SimpleValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n| n.get_name().get_identifier().equals("permits"), |n, reporter| reporter.report(n, UpgradeJavaMessage::new("'permits' identifier is not authorised in this context.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java17))),
}

impl Java17Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java17_validator::Java17Validator {
		let mut self_ = Java17Validator {
			base: Java16Validator::new(),
			..
		};

		// Released Language Features
		// Sealed Classes - https://openjdk.java.net/jeps/409
		self_.add(self_.sealed_not_allowed_as_identifier);
		self_.add(self_.permits_not_allowed_as_identifier);
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_sealed_classes)?;
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_permits_list_in_classes)?;
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java17Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java17Validator {}

impl java::util::function::BiConsumer for Java17Validator {}