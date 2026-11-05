use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct MemberValuePairMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	value_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl MemberValuePairMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::member_value_pair_meta_model::MemberValuePairMetaModel {
		let mut self_ = MemberValuePairMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<MemberValuePair>(), "MemberValuePair", "com.github.javaparser.ast.expr", false, false),
			name_property_meta_model: null,
			value_property_meta_model: null,
		};
		self_
	}
}