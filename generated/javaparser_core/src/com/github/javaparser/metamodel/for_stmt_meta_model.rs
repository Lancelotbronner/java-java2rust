use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::stmt::ForStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ForStmtMetaModel {
	super_node_meta_model: java::util::Optional,
	declared_property_meta_models: java::util::List,
	derived_property_meta_models: java::util::List,
	constructor_parameters: java::util::List,
	r#type: java::lang::Class,
	name: java::lang::String,
	package_name: java::lang::String,
	is_abstract: bool,
	has_wildcard: bool,
	body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	compare_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	initialization_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	update_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ForStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::for_stmt_meta_model::ForStmtMetaModel {
		super(super_base_node_meta_model, ForStmt.class, "ForStmt", "com.github.javaparser.ast.stmt", false, false);
	}
}