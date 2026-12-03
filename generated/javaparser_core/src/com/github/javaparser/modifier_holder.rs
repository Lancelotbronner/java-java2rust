use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;

/// Helper class for {@link GeneratedJavaParser}
struct ModifierHolder {
	modifiers: crate::com::github::javaparser::ast::node_list::NodeList,
	annotations: crate::com::github::javaparser::ast::node_list::NodeList,
	begin: crate::com::github::javaparser::java_token::JavaToken,
}

impl ModifierHolder {
	fn new(begin: &crate::com::github::javaparser::java_token::JavaToken, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::modifier_holder::ModifierHolder {
		let mut self_ = ModifierHolder {
			modifiers: null,
			annotations: null,
			begin: null,
		};

		self_.begin = begin;
		self_.modifiers = crate::com::github::javaparser::utils::utils::Utils::assert_not_null(modifiers)?;
		self_.annotations = annotations;
		self_
	}
}