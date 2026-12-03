use crate::com::github::javaparser::parser_configuration::ParserConfiguration;

/// Suggestion to upgrade the Java language level.
/// A message that can be used to tell the user that a feature is
/// not available in the configured language level.
/// @since 3.24.5
pub struct UpgradeJavaMessage {
	reason: java::lang::String,
	level: crate::com::github::javaparser::parser_configuration::LanguageLevel,
	upgrade_needed: bool,
}

impl UpgradeJavaMessage {
	fn new(reason: &java::lang::String, level: &crate::com::github::javaparser::parser_configuration::LanguageLevel) -> crate::com::github::javaparser::ast::validator::language_level_validations::upgrade_java_message::UpgradeJavaMessage {
		let mut self_ = UpgradeJavaMessage::new(reason, level, true);
		self_
	}

	fn new(reason: &java::lang::String, level: &crate::com::github::javaparser::parser_configuration::LanguageLevel, upgrade_needed: bool) -> crate::com::github::javaparser::ast::validator::language_level_validations::upgrade_java_message::UpgradeJavaMessage {
		let mut self_ = UpgradeJavaMessage {
			reason: null,
			level: null,
			upgrade_needed: false,
		};

		self_.reason = reason;
		self_.level = level;
		self_.upgradeNeeded = upgrade_needed;
		self_
	}

	pub fn to_string(&self) -> java::lang::String {
		return String::format(if self.upgrade_needed { "%s Pay attention that this feature is supported starting from '%s' language level." } else { "%s Pay attention that this feature is no longer supported since '%s' language level." }, self.reason, &self.level.toString()) + " If you need that feature the language level must be configured in the configuration before parsing the source files.";
	}
}