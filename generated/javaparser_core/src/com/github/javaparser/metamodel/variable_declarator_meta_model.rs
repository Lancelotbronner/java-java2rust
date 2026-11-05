use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct VariableDeclaratorMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	initializer_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl VariableDeclaratorMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::variable_declarator_meta_model::VariableDeclaratorMetaModel {
		let mut self_ = VariableDeclaratorMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<VariableDeclarator>(), "VariableDeclarator", "com.github.javaparser.ast.body", false, false),
			initializer_property_meta_model: null,
			name_property_meta_model: null,
			type_property_meta_model: null,
		};
		self_
	}
}