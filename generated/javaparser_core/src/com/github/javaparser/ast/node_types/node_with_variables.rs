use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use crate::com::github::javaparser::ast::r#type::array_type::ArrayType;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::metamodel::derived_property::DerivedProperty;
use java::util::List;
use java::util::Optional;
use java::util::stream::Collectors;

/// A node which has a list of variables.
pub trait NodeWithVariables<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_variables(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn set_variables(&self, variables: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn get_variable(&self, i: i32) -> crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator {
		return self.get_variables().get(i);
	}

	fn set_variable(&self, i: i32, variable_declarator: &crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> N {
		self.get_variables().set(i, variable_declarator)?;
		return self as N;
	}

	fn add_variable(&self, variable_declarator: &crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator) -> N {
		self.get_variables().add(variable_declarator);
		return self as N;
	}

	/// Returns the type that is shared between all variables.
	/// This is a shortcut for when you are certain that all variables share one type.
	/// What makes this difficult is arrays, and being able to set the type.
	/// <br>For {@code int a;} this is int.
	/// <br>For {@code int a,b,c,d;} this is also int.
	/// <br>For {@code int a,b[],c;} this is an assertion error since b is an int[], not an int.
	/// <br>For {@code int a,b;}, then doing setType(String) on b, this is an assertion error. It is also a situation that you don't really want.
	fn get_common_type(&self) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let variables: NodeList<VariableDeclarator> = self.get_variables();
		if variables.is_empty() {
			return Err(AssertionError::new("There is no common type since there are no variables."));
		}
		let r#type: Type = variables.get(0).get_type();
		for i in 1..variables.size() {
			if !variables.get(i).get_type().equals(r#type) {
				return Err(AssertionError::new("The variables do not have a common type."));
			}
		}
		return r#type;
	}

	/// Returns the element type.
	/// <br>For {@code int a;} this is int.
	/// <br>For {@code int a,b,c,d;} this is also int.
	/// <br>For {@code int a,b[],c;} this is also int. Note: no mention of b being an array.
	/// <br>For {@code int a,b;}, then doing setType(String) on b, then calling getElementType(). This is an assertion error. It is also a situation that you don't really want.
	fn get_element_type(&self) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let variables: NodeList<VariableDeclarator> = self.get_variables();
		if variables.is_empty() {
			return Err(AssertionError::new("There is no element type since there are no variables."));
		}
		let r#type: Type = variables.get(0).get_type().get_element_type();
		for i in 1..variables.size() {
			if !variables.get(i).get_type().get_element_type().equals(r#type) {
				return Err(AssertionError::new("The variables do not have a common type."));
			}
		}
		return r#type;
	}

	/// Sets the type of all variables.
	/// Erases any existing type.
	/// This is a shortcut for setting a type on all variable declarators separately.
	fn set_all_types(&self, new_type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> N {
		for variable in self.get_variables() {
			variable.set_type(new_type)?;
		}
		return self as N;
	}

	/// Returns the type that maximum shared type between all variables.
	/// The minimum common type does never include annotations on the array level.
	/// <p>
	/// <br>For {@code int a;} this is int.
	/// <br>For {@code int a,b,c,d;} this is also int.
	/// <br>For {@code int a,b[],c;} this is also int.
	/// <br>For {@code int[] a[][],b[],c[][];} this is int[][].
	fn get_maximum_common_type(&self) -> java::util::Optional {
		return crate::com::github::javaparser::ast::node_types::node_with_variables::NodeWithVariables::calculate_maximum_common_type(&self.get_variables().stream().map(|v| v.get_type()).collect(&Collectors::toList()));
	}

	fn calculate_maximum_common_type(types: &java::util::List) -> java::util::Optional {
		let helper: Helper = Helper::new();
		let mut level: i32 = 0;
		let mut keep_going: bool = true;
		// including also the annotations
		while keep_going {
			/* final */ let current_level: i32 = level;
			// Now, given that equality on nodes consider the position the simplest way is to compare
			// the pretty-printed string got for a node. We just check all them are the same and if they
			// are we just just is not null
			let values: [Object; _] = types.stream().map(|v| {
				let t: Optional = helper.to_array_level(v, current_level);
				return t.map(Node::toString).orElse(null);
			}).distinct().toArray();
			if values.length == 1 && values[0] != null {
				level += 1;
			} else {
				keep_going = false;
			}
		}
		return helper.to_array_level(&types.get(0), { level -= 1; level });
	}
}

struct Helper;

impl Helper {
	// Conceptually: given a type we start from the Element Type and get as many array levels as indicated
	// From the implementation point of view we start from the actual type and we remove how many array
	// levels as needed to get the target level of arrays
	// It returns null if the type has less array levels then the desired target
	fn to_array_level(&self, r#type: &mut crate::com::github::javaparser::ast::r#type::r#type::Type, level: i32) -> java::util::Optional {
		if level > r#type.get_array_level() {
			return Optional::empty();
		}
		for i in ((level + 1)..(type.getArrayLevel() + 1)).rev() {
			if !(java::lang::instance_of::<ArrayType>(r#type)) {
				return Optional::empty();
			}
			r#type = (r#type as ArrayType).get_component_type();
		}
		return Optional::of(r#type);
	}
}