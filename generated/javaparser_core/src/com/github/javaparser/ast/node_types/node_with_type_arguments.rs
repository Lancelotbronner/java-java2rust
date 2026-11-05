use crate::com::github::javaparser::ast::node_list::NodeList::nodeList;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::metamodel::derived_property::DerivedProperty;
use java::util::Optional;

/// A node that can have type arguments.
/// <p>
/// <pre>
/// new X();        --&gt; typeArguments == Optional is empty
/// new X&lt;&gt;();      --&gt; typeArguments = [], diamondOperator = true
/// new X&lt;C,D&gt;();   --&gt; typeArguments = [C,D], diamondOperator = false
/// </pre>
/// Only ObjectCreationExpr uses the diamond operator.
/// On other nodes it is treated the same as the first case.
pub trait NodeWithTypeArguments<N: crate::com::github::javaparser::ast::node::Node> {
	/// @return the types that can be found in the type arguments: {@code  <String, Integer>}.
	fn get_type_arguments(&self) -> java::util::Optional;

	/// Allows you to set the generic arguments
	/// @param typeArguments The list of types of the generics, can be null
	fn set_type_arguments(&self, type_arguments: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	/// @return whether the type arguments look like {@code <>}.
	fn is_using_diamond_operator(&self) -> bool {
		return self.get_type_arguments().isPresent() && self.get_type_arguments().get().is_empty();
	}

	/// Sets the type arguments to {@code <>}.
	fn set_diamond_operator(&self) -> N {
		return self.set_type_arguments(NodeList::new());
	}

	/// Removes all type arguments, including the surrounding {@code <>}.
	fn remove_type_arguments(&self) -> N {
		return self.set_type_arguments(null as NodeList<Type>);
	}

	fn set_type_arguments(&self, type_arguments: &[crate::com::github::javaparser::ast::r#type::r#type::Type]) -> N {
		return self.set_type_arguments(&crate::com::github::javaparser::ast::node_list::NodeList::node_list(type_arguments));
	}
}