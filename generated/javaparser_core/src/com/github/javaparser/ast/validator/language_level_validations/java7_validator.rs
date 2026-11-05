use crate::com::github::javaparser::ast::expr::Expression;
use crate::com::github::javaparser::ast::stmt::TryStmt;
use crate::com::github::javaparser::ast::r#type::UnionType;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;

/// This validator validates according to Java 7 syntax rules.
pub struct Java7Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java6_validator::Java6Validator,
	try_with_limited_resources: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
	multi_catch: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
}

impl Java7Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java7_validator::Java7Validator {
		Java6Validator::new();
		self.remove(self.base.base.generics_without_diamond_operator)?;
		self.replace(self.base.base.base.base.base.base.base.try_without_resources, self.try_with_limited_resources);
		self.remove(self.base.base.base.base.base.base.base.no_binary_integer_literals)?;
		self.remove(self.base.base.base.base.base.base.base.no_underscores_in_integer_literals)?;
		self.replace(self.base.base.base.base.base.base.base.no_multi_catch, self.multi_catch);
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java7Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java7Validator {}

impl java::util::function::BiConsumer for Java7Validator {}