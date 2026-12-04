use crate::com::github::javaparser::ast::r#type::var_type::VarType;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::var_validator::VarValidator;

/// This validator validates according to Java 10 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/10/">https://openjdk.java.net/projects/jdk/10/</a>
pub struct Java10Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java9_validator::Java9Validator,
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<VarType>(), VarValidator::new(false)),
}

impl Java10Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java10_validator::Java10Validator {
		let mut self_ = Java10Validator {
			base: Java9Validator::new(),
			..
		};

		// Released Language Features
		{
			/* 
	             * Java 10 released local variable type inference in for and try-with (JEP286).
	             * Java 11 released local variable type inference for lambda parameters also (JEP323)
	             */ 
			self_.add(self_.var_only_on_local_variable_definition_and_for_and_try);
		}
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java10Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java10Validator {}

impl java::util::function::BiConsumer for Java10Validator {}