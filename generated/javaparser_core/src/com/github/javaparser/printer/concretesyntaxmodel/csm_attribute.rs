use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr;
use crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty;
use crate::com::github::javaparser::printer::source_printer::SourcePrinter;

pub struct CsmAttribute {
	property: crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty,
}

impl CsmAttribute {
	pub fn get_property(&self) -> crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty {
		return self.property;
	}

	pub fn new(property: &crate::com::github::javaparser::ast::observer::observable_property::ObservableProperty) -> crate::com::github::javaparser::printer::concretesyntaxmodel::csm_attribute::CsmAttribute {
		let mut self_ = CsmAttribute {
			property: null,
		};

		self_.property = property;
		self_
	}

	pub fn pretty_print(&self, node: &crate::com::github::javaparser::ast::node::Node, printer: &crate::com::github::javaparser::printer::source_printer::SourcePrinter) /* thrown(java.lang.RuntimeException) */ {
		let value: Object = self.property.get_raw_value(node)?;
		printer.print(&PrintingHelper::print_to_string(value));
	}

	/// Obtain the token type corresponding to the specific value of the attribute.
	/// For example, to the attribute "Operator" different token could correspond like PLUS or MINUS.
	/// @param tokenText Operator's token text
	pub fn get_token_type(&self, node: &crate::com::github::javaparser::ast::node::Node, text: &java::lang::String, token_text: &java::lang::String) -> i32 {
		match self.property {
			ObservableProperty::Identifier => GeneratedJavaParserConstants.IDENTIFIER,
			ObservableProperty::Type => {
				let expected_image: String = "\"" + text.toLowerCase() + "\"";
				for i in 0..GeneratedJavaParserConstants.tokenImage.length {
					if GeneratedJavaParserConstants.tokenImage[i].equals(expected_image) {
						return i;
					}
				}
				return Err(RuntimeException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("Attribute '%s' does not corresponding to any expected value. Text: %s", &self.property.camel_case_name(), text)));
			},
			ObservableProperty::Keyword => {
			},
			ObservableProperty::Operator => {
				let expected_image: String = "\"" + token_text.toLowerCase() + "\"";
				for i in 0..GeneratedJavaParserConstants.tokenImage.length {
					if GeneratedJavaParserConstants.tokenImage[i].equals(expected_image) {
						return i;
					}
				}
				return Err(RuntimeException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("Attribute '%s' does not corresponding to any expected value. Text: %s", &self.property.camel_case_name(), token_text)));
			},
			ObservableProperty::Value => {
				if java::lang::instance_of::<IntegerLiteralExpr>(node) {
					return GeneratedJavaParserConstants.INTEGER_LITERAL;
				}
			},
			ObservableProperty::Name => GeneratedJavaParserConstants.IDENTIFIER,
		}
		return Err(UnsupportedOperationException::new("getTokenType does not know how to handle property " + self.property + " with text: " + text));
	}

	pub fn to_string(&self) -> java::lang::String {
		return String::format("%s(property:%s)", &self.getClass().getSimpleName(), &self.get_property());
	}
}

impl crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement for CsmAttribute {}