use crate::com::github::javaparser::*;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;

/// Helper class for {@link GeneratedJavaParser}
struct ModifierHolder {
	modifiers: NodeList,
	annotations: NodeList,
	begin: JavaToken,
}

impl ModifierHolder {
	fn new(begin: &JavaToken, modifiers: &NodeList, annotations: &NodeList) /* thrown(java.lang.AssertionError) */ -> ModifierHolder {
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