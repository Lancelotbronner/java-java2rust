use crate::com::github::javaparser::metamodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::literal_string_value_expr::LiteralStringValueExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct LiteralStringValueExprMetaModel {
	base: LiteralExprMetaModel,
	value_property_meta_model: PropertyMetaModel,
}

impl LiteralStringValueExprMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> LiteralStringValueExprMetaModel {
		LiteralStringValueExprMetaModel {
			base: LiteralExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<LiteralStringValueExpr>(), "LiteralStringValueExpr", "com.github.javaparser.ast.expr", true, false),
			value_property_meta_model: null,
		}
	}

	fn new(super_node_meta_model: &Optional, r#type: &Class, name: &String, package_name: &String, is_abstract: bool, has_wildcard: bool) -> LiteralStringValueExprMetaModel {
		LiteralStringValueExprMetaModel {
			base: LiteralExprMetaModel::new(super_node_meta_model, r#type, name, package_name, is_abstract, has_wildcard),
			value_property_meta_model: null,
		}
	}
}