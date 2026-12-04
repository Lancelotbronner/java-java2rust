use crate::com::github::javaparser::ast::r#type::var_type::VarType;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::var_validator::VarValidator;

/// This validator validates according to Java 11 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/11/">https://openjdk.java.net/projects/jdk/11/</a>
pub struct Java11Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java10_validator::Java10Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<VarType>(), VarValidator::new(true)),
}

impl Java11Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java11_validator::Java11Validator {
		let mut self_ = Java11Validator {
			base: Java10Validator::new(),
			..
		};

		{
			/* 
	             * Java 10 released local variable type inference in for and try-with (JEP286).
	             * Java 11 released local variable type inference for lambda parameters also (JEP323)
	             */ 
			self_.replace(self_.base.var_only_on_local_variable_definition_and_for_and_try, self_.var_also_in_lambda_parameters);
		}
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java11Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java11Validator {}

impl java::util::function::BiConsumer for Java11Validator {}