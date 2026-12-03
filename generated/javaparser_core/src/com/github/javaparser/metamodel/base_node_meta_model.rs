use crate::com::github::javaparser::utils::utils::Utils::decapitalize;
use crate::com::github::javaparser::ast::all_fields_constructor::AllFieldsConstructor;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use java::lang::reflect::Constructor;
use java::lang::reflect::InvocationTargetException;
use java::util::ArrayList;
use java::util::List;
use java::util::Map;
use java::util::Optional;

/// Meta-data about all classes in the AST. These are all Nodes, except NodeList.
pub struct BaseNodeMetaModel {
	super_node_meta_model: java::util::Optional,
	declared_property_meta_models: java::util::List,
	derived_property_meta_models: java::util::List,
	constructor_parameters: java::util::List,
	r#type: java::lang::Class,
	name: java::lang::String,
	package_name: java::lang::String,
	is_abstract: bool,
	has_wildcard: bool,
}

impl BaseNodeMetaModel {
	pub fn new(super_node_meta_model: &java::util::Optional, r#type: &java::lang::Class, name: &java::lang::String, package_name: &java::lang::String, is_abstract: bool, has_wildcard: bool) -> crate::com::github::javaparser::metamodel::base_node_meta_model::BaseNodeMetaModel {
		let mut self_ = BaseNodeMetaModel {
			super_node_meta_model: null,
			declared_property_meta_models: null,
			derived_property_meta_models: null,
			constructor_parameters: null,
			r#type: null,
			name: null,
			package_name: null,
			is_abstract: false,
			has_wildcard: false,
		};

		self_.superNodeMetaModel = super_node_meta_model;
		self_.type = r#type;
		self_.name = name;
		self_.packageName = package_name;
		self_.isAbstract = is_abstract;
		self_.hasWildcard = has_wildcard;
		self_
	}

	/// @return is this the meta model for this node class?
	pub fn is(&self, c: &java::lang::Class) -> bool {
		return self.r#type.equals(c);
	}

	/// @return package name + class name
	pub fn get_qualified_class_name(&self) -> java::lang::String {
		return self.package_name + "." + self.name;
	}

	/// @return the meta model for the node that this node extends. Note that this is to be used to find properties
	/// defined in superclasses of a Node.
	pub fn get_super_node_meta_model(&self) -> java::util::Optional {
		return self.super_node_meta_model;
	}

	/// @return a list of all properties declared directly in this node (not its parent nodes.) These are also available
	/// as fields.
	pub fn get_declared_property_meta_models(&self) -> java::util::List {
		return self.declared_property_meta_models;
	}

	pub fn get_derived_property_meta_models(&self) -> java::util::List {
		return self.derived_property_meta_models;
	}

	/// @return a list of all properties that describe the parameters to the all-fields (but not "range" and "comment")
	/// constructor, in the order of appearance in the constructor parameter list.
	pub fn get_constructor_parameters(&self) -> java::util::List {
		return self.constructor_parameters;
	}

	/// @return a list of all properties in this node and its parents. Note that a new list is created every time this
	/// method is called.
	pub fn get_all_property_meta_models(&self) -> java::util::List {
		let all_property_meta_models: List = ArrayList::new(&self.get_declared_property_meta_models());
		let mut walk_node: BaseNodeMetaModel = self;
		while walk_node.get_super_node_meta_model().isPresent() {
			walk_node = walk_node.get_super_node_meta_model().get();
			all_property_meta_models.addAll(&walk_node.get_declared_property_meta_models());
		}
		return all_property_meta_models;
	}

	pub fn is_instance_of_meta_model(&self, base_meta_model: &crate::com::github::javaparser::metamodel::base_node_meta_model::BaseNodeMetaModel) -> bool {
		if self == base_meta_model {
			return true;
		}
		if self.is_root_node() {
			return false;
		}
		return self.get_super_node_meta_model().get().is_instance_of_meta_model(base_meta_model);
	}

	/// @return the class for this AST node type.
	pub fn get_type(&self) -> java::lang::Class {
		return self.r#type;
	}

	/// @return the package containing this AST node class.
	pub fn get_package_name(&self) -> java::lang::String {
		return self.package_name;
	}

	/// @return whether this AST node is abstract.
	pub fn is_abstract(&self) -> bool {
		return self.is_abstract;
	}

	/// @return whether this AST node has a &lt;?&gt; at the end of its type.
	pub fn has_wildcard(&self) -> bool {
		return self.has_wildcard;
	}

	/// @return whether this AST node is the root node, meaning that it is the meta model for "Node": "NodeMetaModel".
	pub fn is_root_node(&self) -> bool {
		return !self.super_node_meta_model.isPresent();
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let class_meta_model: BaseNodeMetaModel = o as BaseNodeMetaModel;
		if !self.r#type.equals(class_meta_model.type) {
			return false;
		}
		return true;
	}

	pub fn hash_code(&self) -> i32 {
		return self.r#type.hashCode();
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.name;
	}

	/// @return the type name, with generics.
	pub fn get_type_name_generified(&self) -> java::lang::String {
		if self.has_wildcard {
			return self.get_type_name() + "<?>";
		}
		return self.get_type_name();
	}

	/// @return the raw type name, so nothing but the name.
	pub fn get_type_name(&self) -> java::lang::String {
		return self.r#type.getSimpleName();
	}

	/// The name of the field in JavaParserMetaModel for this node meta model.
	pub fn get_meta_model_field_name(&self) -> java::lang::String {
		return crate::com::github::javaparser::utils::utils::Utils::decapitalize(&self.getClass().getSimpleName());
	}

	/// Creates a new node of this type.
	/// @param parameters a map of propertyName -&gt; value.
	/// This should at least contain a pair for every required property for this node.
	pub fn construct(&self, parameters: &java::util::Map) -> crate::com::github::javaparser::ast::node::Node {
		for constructor in self.get_type().getConstructors() {
			if constructor.getAnnotation(java::lang::class_of::<AllFieldsConstructor>()) != null {
				let r0 = 'try0: {
					let param_array: [Option<Object>; constructor.getParameterCount()] = [None; constructor.getParameterCount()];
					let mut i: i32 = 0;
					for constructor_parameter in self.get_constructor_parameters() {
						param_array[i] = parameters.get(&constructor_parameter.get_name());
						if param_array[i] == null && constructor_parameter.is_required() {
							if constructor_parameter.is_node_list() {
								param_array[i] = NodeList::new();
							}
						// We could have more defaults here.
						}
						i += 1;
					}
					return constructor.newInstance(param_array) as Node;
					break 'try0 Ok(());
				};
				match r0 {
					Err(e) if java::lang::instance_of::<InstantiationException>(e) || java::lang::instance_of::<IllegalAccessException>(e) || java::lang::instance_of::<InvocationTargetException>(e) => {
						break 'try0 Err(RuntimeException::new(e));
					},
					Err(_) => (),
					Ok(_) => {
						return constructor.newInstance(param_array) as Node;
					}
				}
			}
		}
		return Err(IllegalStateException::new());
	}
}