use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::getterName;
use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::setterName;
use crate::com::github::javaparser::ast::node::Node;
use java::lang::reflect::Field;
use java::util::Optional;

/// Meta-data about a property of a node in the AST.
pub struct PropertyMetaModel {
	containing_node_meta_model: crate::com::github::javaparser::metamodel::base_node_meta_model::BaseNodeMetaModel,
	name: java::lang::String,
	r#type: java::lang::Class,
	node_reference: java::util::Optional,
	is_optional: bool,
	is_non_empty: bool,
	is_node_list: bool,
	has_wildcard: bool,
}

impl PropertyMetaModel {
	pub fn new(containing_node_meta_model: &crate::com::github::javaparser::metamodel::base_node_meta_model::BaseNodeMetaModel, name: &java::lang::String, r#type: &java::lang::Class, node_reference: &java::util::Optional, is_optional: bool, is_non_empty: bool, is_node_list: bool, has_wildcard: bool) -> crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel {
		let mut self_ = PropertyMetaModel {
			containing_node_meta_model: null,
			name: null,
			r#type: null,
			node_reference: null,
			is_optional: false,
			is_non_empty: false,
			is_node_list: false,
			has_wildcard: false,
		};

		self_.containingNodeMetaModel = containing_node_meta_model;
		self_.name = name;
		self_.type = r#type;
		self_.nodeReference = node_reference;
		self_.isOptional = is_optional;
		self_.isNonEmpty = is_non_empty;
		self_.isNodeList = is_node_list;
		self_.hasWildcard = has_wildcard;
		self_
	}

	/// @return is this the field fieldName on class c?
	pub fn is(&self, c: &java::lang::Class, field_name: &java::lang::String) -> bool {
		return self.containing_node_meta_model.is(c) && self.name.equals(field_name);
	}

	/// @return is this fields called fieldName?
	pub fn is(&self, field_name: &java::lang::String) -> bool {
		return self.name.equals(field_name);
	}

	/// @return the name used in the AST for the setter
	pub fn get_setter_method_name(&self) -> java::lang::String {
		return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::setter_name(self.name);
	}

	/// @return the name used in the AST for the getter
	pub fn get_getter_method_name(&self) -> java::lang::String {
		return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::getter_name(self.r#type, self.name);
	}

	/// @return the NodeMetaModel that "has" this property.
	pub fn get_containing_node_meta_model(&self) -> crate::com::github::javaparser::metamodel::base_node_meta_model::BaseNodeMetaModel {
		return self.containing_node_meta_model;
	}

	/// @return the name of the property. This is equal to the name of the field in the AST.
	pub fn get_name(&self) -> java::lang::String {
		return self.name;
	}

	/// @return if this property is a String or a NodeList: whether it may be empty.
	pub fn is_non_empty(&self) -> bool {
		return self.is_non_empty;
	}

	/// @return the class of the field.
	pub fn get_type(&self) -> java::lang::Class {
		return self.r#type;
	}

	/// @return if this property is a Node, this will get the node meta model.
	pub fn get_node_reference(&self) -> java::util::Optional {
		return self.node_reference;
	}

	/// @return whether this property is optional.
	pub fn is_optional(&self) -> bool {
		return self.is_optional;
	}

	/// @return whether this property is not optional.
	pub fn is_required(&self) -> bool {
		return !self.is_optional;
	}

	/// @return whether this property is contained in a NodeList.
	pub fn is_node_list(&self) -> bool {
		return self.is_node_list;
	}

	/// @return whether this property has a wildcard following it, like BodyDeclaration&lt;?&gt;.
	pub fn has_wildcard(&self) -> bool {
		return self.has_wildcard;
	}

	/// @return whether this property is not a list or set.
	pub fn is_singular(&self) -> bool {
		return !self.is_node_list;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "(" + self.get_type_name() + ")\t" + self.containing_node_meta_model + "#" + self.name;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: PropertyMetaModel = o as PropertyMetaModel;
		if !self.name.equals(that.name) {
			return false;
		}
		if !self.r#type.equals(that.type) {
			return false;
		}
		return true;
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.name.hashCode();
		result = 31 * result + self.r#type.hashCode();
		return result;
	}

	/// @return the type of a single element of this property, so no Optional or NodeList.
	pub fn get_type_name_generified(&self) -> java::lang::String {
		if self.has_wildcard {
			return self.get_type_name() + "<?>";
		}
		return self.get_type_name();
	}

	/// @return the raw type of a single element of this property, so nothing but the name.
	pub fn get_type_name(&self) -> java::lang::String {
		return self.r#type.getSimpleName();
	}

	/// @return the type that is returned from getters in the AST.
	pub fn get_type_name_for_getter(&self) -> java::lang::String {
		if self.is_optional {
			return "Optional<" + self.get_type_name_for_setter() + ">";
		}
		return self.get_type_name_for_setter();
	}

	/// @return the type that is passed to setters in the AST.
	pub fn get_type_name_for_setter(&self) -> java::lang::String {
		if self.is_node_list {
			return "NodeList<" + self.get_type_name_generified() + ">";
		}
		return self.get_type_name_generified();
	}

	/// @return is this property an AST Node?
	pub fn is_node(&self) -> bool {
		return self.get_node_reference().isPresent();
	}

	/// The name of the field in the containing BaseNodeMetaModel for this property meta model.
	pub fn get_meta_model_field_name(&self) -> java::lang::String {
		return self.get_name() + "PropertyMetaModel";
	}

	/// @return is this property an attribute, meaning: not a node?
	pub fn is_attribute(&self) -> bool {
		return !self.is_node();
	}

	/// Introspects the node to get the value from this field.
	/// Note that an optional empty field will return null here.
	pub fn get_value(&self, node: &crate::com::github::javaparser::ast::node::Node) -> java::lang::Object {
		let r0 = 'try0: {
			{
				let mut c: Class = node.getClass();
				while c != null {
					let fields: [Field; _] = c.getDeclaredFields();
					for class_field in fields {
						if class_field.getName().equals(&self.get_name()) {
							class_field.setAccessible(true);
							return class_field.get(node);
						}
					}
					c = c.getSuperclass();
				}
			}
			break 'try0 Err(NoSuchFieldError::new(&self.get_name()));
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<IllegalAccessException>(e) => {
				return Err(RuntimeException::new(e));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}
}