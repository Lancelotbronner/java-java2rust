use crate::com::github::javaparser::ast::CompilationUnit;
use crate::com::github::javaparser::ast::Generated;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct CompilationUnitMetaModel {
	super_node_meta_model: /* Java */ java::util::Optional /**/,
	declared_property_meta_models: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	derived_property_meta_models: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	constructor_parameters: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	type_: /* Java */ java::lang::Class /**/,
	name: String,
	package_name: String,
	is_abstract: bool,
	has_wildcard: bool,
	imports_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	module_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	package_declaration_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	types_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl CompilationUnitMetaModel {
	fn new(super_base_node_meta_model: &/* Java */ java::util::Optional /**/) -> com::github::javaparser::metamodel::compilation_unit_meta_model::CompilationUnitMetaModel {
		super(super_base_node_meta_model, CompilationUnit.class, "CompilationUnit", "com.github.javaparser.ast", false, false);
	}
}