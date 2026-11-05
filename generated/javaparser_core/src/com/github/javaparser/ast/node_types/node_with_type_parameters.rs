use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseTypeParameter;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;

/// A node that can have type parameters.
/// <pre>
/// class X {}        --&gt; typeParameters == []
/// class X&lt;&gt; {}      --&gt; does not occur.
/// class X&lt;C,D&gt; {}   --&gt; typeParameters = [C,D]
/// </pre>
pub trait NodeWithTypeParameters<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_type_parameters(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn get_type_parameter(&self, i: i32) -> crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter {
		return self.get_type_parameters().get(i);
	}

	fn set_type_parameter(&self, i: i32, type_parameter: &crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter) -> N {
		self.get_type_parameters().set(i, type_parameter)?;
		return self as N;
	}

	fn add_type_parameter(&self, type_parameter: &crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter) -> N {
		self.get_type_parameters().add(type_parameter);
		return self as N;
	}

	/// Adds a type parameter like {@code X extends Serializable}
	fn add_type_parameter(&self, type_parameter: &java::lang::String) -> N {
		return self.add_type_parameter(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_type_parameter(type_parameter));
	}

	fn set_type_parameters(&self, type_parameters: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn is_generic(&self) -> bool {
		return self.get_type_parameters().size() > 0;
	}
}