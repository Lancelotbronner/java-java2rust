use crate::com::github::javaparser::ast::expr::expression::Expression;
use crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt;
use crate::com::github::javaparser::ast::r#type::union_type::UnionType;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;

/// This validator validates according to Java 7 syntax rules.
pub struct Java7Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java6_validator::Java6Validator,
	try_with_limited_resources: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
	multi_catch: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
}

impl Java7Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java7_validator::Java7Validator {
		let mut self_ = Java7Validator {
			base: Java6Validator::new(),
			try_with_limited_resources: null,
			multi_catch: null,
		};

		self_.remove(self_.base.base.generics_without_diamond_operator)?;
		self_.replace(self_.base.base.base.base.base.base.base.try_without_resources, self_.try_with_limited_resources);
		self_.remove(self_.base.base.base.base.base.base.base.no_binary_integer_literals)?;
		self_.remove(self_.base.base.base.base.base.base.base.no_underscores_in_integer_literals)?;
		self_.replace(self_.base.base.base.base.base.base.base.no_multi_catch, self_.multi_catch);
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java7Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java7Validator {}

impl java::util::function::BiConsumer for Java7Validator {}