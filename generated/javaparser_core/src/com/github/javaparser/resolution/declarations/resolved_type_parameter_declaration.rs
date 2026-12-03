use crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;
use java::util::Optional;

/// Declaration of a type parameter.
/// For example:
/// <p>
/// class A&lt;E extends String&gt;{}
/// </p>
/// <p>
/// In this case <b>E</b> would be a type parameter.
/// @author Federico Tomassetti
pub trait ResolvedTypeParameterDeclaration: crate::com::github::javaparser::resolution::declarations::resolved_type_declaration::ResolvedTypeDeclaration {
	/// Instantiate a TypeParameter defined on a Type with the given data.
	fn on_type(name: &java::lang::String, class_q_name: &java::lang::String, bounds: &java::util::List) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration {
		return Anon::new();
	}

	/// Name of the type parameter.
	fn get_name(&self) -> java::lang::String;

	/// Is the type parameter been defined on a type?
	fn declared_on_type(&self) -> bool {
		return (java::lang::instance_of::<ResolvedReferenceTypeDeclaration>(self.get_container()));
	}

	/// Is the type parameter been defined on a method?
	fn declared_on_method(&self) -> bool {
		return (java::lang::instance_of::<ResolvedMethodDeclaration>(self.get_container()));
	}

	/// Is the type parameter been defined on a constructor?
	fn declared_on_constructor(&self) -> bool {
		return (java::lang::instance_of::<ResolvedConstructorDeclaration>(self.get_container()));
	}

	/// The package name of the type bound(s).
	/// This is unsupported because there is no package for a Type Parameter, only for its container.
	fn get_package_name(&self) -> java::lang::String {
		return Err(UnsupportedOperationException::new());
	}

	/// The class(es) wrapping the type bound(s).
	/// This is unsupported because there is no class for a Type Parameter, only for its container.
	fn get_class_name(&self) -> java::lang::String {
		return Err(UnsupportedOperationException::new());
	}

	/// The qualified name of the Type Parameter.
	/// It is composed by the qualified name of the container followed by a dot and the name of the Type Parameter.
	/// The qualified name of a method is its qualified signature.
	fn get_qualified_name(&self) -> java::lang::String {
		return String::format("%s.%s", &self.get_container_id(), &self.get_name());
	}

	/// The qualified name of the container.
	fn get_container_qualified_name(&self) -> java::lang::String;

	/// The ID of the container. See TypeContainer.getId
	fn get_container_id(&self) -> java::lang::String;

	/// The TypeParametrizable of the container. Can be either a ReferenceTypeDeclaration or a MethodLikeDeclaration
	fn get_container(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable;

	/// The bounds specified for the type parameter.
	/// For example:
	/// "extends A" or "super B"
	fn get_bounds(&self) -> java::util::List;

	/// Has the type parameter a bound?
	fn has_bound(&self) -> bool {
		return self.has_lower_bound() || self.has_upper_bound();
	}

	/// Has the type parameter a lower bound?
	fn has_lower_bound(&self) -> bool {
		for b in self.get_bounds() {
			if b.is_super() {
				return true;
			}
		}
		return false;
	}

	/// Has the type parameter an upper bound?
	fn has_upper_bound(&self) -> bool {
		for b in self.get_bounds() {
			if b.is_extends() {
				return true;
			}
		}
		return false;
	}

	/// Get the type used as lower bound.
	/// @throws IllegalStateException if there is no lower bound
	fn get_lower_bound(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		for b in self.get_bounds() {
			if b.is_super() {
				return b.get_type();
			}
		}
		return Err(IllegalStateException::new());
	}

	/// Get the type used as upper bound.
	/// @throws IllegalStateException if there is no upper bound
	fn get_upper_bound(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		for b in self.get_bounds() {
			if b.is_extends() {
				return b.get_type();
			}
		}
		return Err(IllegalStateException::new());
	}

	fn as_type_parameter(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration {
		return self;
	}

	fn is_type_parameter(&self) -> bool {
		return true;
	}

	/// Return true if the Type variable is bounded
	fn is_bounded(&self) -> bool {
		return !self.is_unbounded();
	}

	/// Return true if the Type variable is unbounded
	fn is_unbounded(&self) -> bool {
		return self.get_bounds().isEmpty();
	}

	/*
	     * Return an Object ResolvedType
	     */
	fn object(&self) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
}

struct Anon;

impl Anon {
	pub fn get_name(&self) -> java::lang::String {
		return name;
	}

	pub fn declared_on_type(&self) -> bool {
		return true;
	}

	pub fn declared_on_method(&self) -> bool {
		return false;
	}

	pub fn declared_on_constructor(&self) -> bool {
		return false;
	}

	pub fn get_container_qualified_name(&self) -> java::lang::String {
		return class_q_name;
	}

	pub fn get_container_id(&self) -> java::lang::String {
		return class_q_name;
	}

	pub fn get_container(&self) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parametrizable::ResolvedTypeParametrizable {
		unimplemented!();
	}

	pub fn get_bounds(&self) -> java::util::List {
		return bounds;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "TypeParameter onType " + name;
	}

	pub fn container_type(&self) -> java::util::Optional {
		return Err(UnsupportedOperationException::new());
	}

	pub fn object(&self) -> crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		return Err(UnsupportedOperationException::new());
	}
}

/// A Bound on a Type Parameter.
struct Bound {
	extends_bound: bool,
	r#type: crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl Bound {
	fn new(extends_bound: bool, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::Bound {
		let mut self_ = Bound {
			extends_bound: false,
			r#type: null,
		};

		self_.extendsBound = extends_bound;
		self_.type = r#type;
		self_
	}

	/// Create an extends bound with the given type:
	/// <p>
	/// extends "given type"
	/// </p>
	pub fn extends_bound(r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::Bound {
		return Bound::new(true, r#type);
	}

	/// Create a super bound with the given type:
	/// <p>
	/// super "given type"
	/// </p>
	pub fn super_bound(r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::Bound {
		return Bound::new(false, r#type);
	}

	/// Get the type used in the Bound.
	pub fn get_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.r#type;
	}

	/// Is this an extends bound?
	pub fn is_extends(&self) -> bool {
		return self.extends_bound;
	}

	/// Is this a super bound?
	pub fn is_super(&self) -> bool {
		return !self.is_extends();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "Bound{" + "extendsBound=" + self.extends_bound + ", type=" + self.r#type + '}';
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let bound: Bound = o as Bound;
		if self.extends_bound != bound.extendsBound {
			return false;
		}
		return if self.r#type != null { self.r#type.equals(bound.type) } else { bound.type == null };
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = (if self.extends_bound { 1 } else { 0 });
		result = 31 * result + (if self.r#type != null { self.r#type.hashCode() } else { 0 });
		return result;
	}
}