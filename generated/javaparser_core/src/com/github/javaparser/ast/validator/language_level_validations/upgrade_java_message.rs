use crate::com::github::javaparser::ParserConfiguration;

/// Suggestion to upgrade the Java language level.
/// A message that can be used to tell the user that a feature is
/// not available in the configured language level.
/// @since 3.24.5
pub struct UpgradeJavaMessage {
	reason: java::lang::String,
	level: LanguageLevel,
	upgrade_needed: bool,
}

impl UpgradeJavaMessage {
	fn new(reason: &java::lang::String, level: &LanguageLevel) -> crate::com::github::javaparser::ast::validator::language_level_validations::upgrade_java_message::UpgradeJavaMessage {
		UpgradeJavaMessage::new(reason, level, true);
	}

	fn new(reason: &java::lang::String, level: &LanguageLevel, upgrade_needed: bool) -> crate::com::github::javaparser::ast::validator::language_level_validations::upgrade_java_message::UpgradeJavaMessage {
		self.reason = reason;
		self.level = level;
		self.upgradeNeeded = upgrade_needed;
	}

	pub fn to_string(&self) -> java::lang::String {
		return String::format(if self.upgrade_needed { "%s Pay attention that this feature is supported starting from '%s' language level." } else { "%s Pay attention that this feature is no longer supported since '%s' language level." }, self.reason, &self.level.toString()) + " If you need that feature the language level must be configured in the configuration before parsing the source files.";
	}
}