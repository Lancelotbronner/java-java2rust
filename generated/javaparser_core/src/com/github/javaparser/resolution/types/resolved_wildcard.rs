use crate::com::github::javaparser::resolution::types::*;
use java::lang::*;
use crate::com::github::javaparser::resolution::context::Context;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use java::util::List;
use java::util::Map;

/// A wildcard can be:
/// - unbounded (?)
/// - have a lower bound (? super Number)
/// - have an upper bound (? extends Number)
/// It is not possible to have both a lower and an upper bound at the same time.
/// @author Federico Tomassetti
pub struct ResolvedWildcard {
	r#type: BoundType,
	bounded_type: ResolvedType,
}

impl ResolvedWildcard {
	fn new(r#type: &BoundType, bounded_type: &ResolvedType) /* thrown(java.lang.IllegalArgumentException) */ -> ResolvedWildcard {
		let mut self_ = ResolvedWildcard {
			r#type: null,
			bounded_type: null,
		};

		if r#type == null && bounded_type != null {
			return Err(IllegalArgumentException::new());
		}
		if r#type != null && bounded_type == null {
			return Err(IllegalArgumentException::new());
		}
		self_.type = r#type;
		self_.boundedType = bounded_type;
		self_
	}

	pub fn super_bound(r#type: &ResolvedType) -> ResolvedWildcard {
		return ResolvedWildcard::new(crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Super, r#type);
	}

	pub fn extends_bound(r#type: &ResolvedType) -> ResolvedWildcard {
		return ResolvedWildcard::new(crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends, r#type);
	}

	pub fn to_string(&self) -> String {
		return "WildcardUsage{" + "type=" + self.r#type + ", boundedType=" + self.bounded_type + '}';
	}

	pub fn is_wildcard(&self) -> bool {
		return true;
	}

	pub fn as_wildcard(&self) -> ResolvedWildcard {
		return self;
	}

	pub fn equals(&self, o: &Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<ResolvedWildcard>(o)) {
			return false;
		}
		let that: ResolvedWildcard = o as ResolvedWildcard;
		if if self.bounded_type != null { !self.bounded_type.equals(that.boundedType) } else { that.boundedType != null } {
			return false;
		}
		if self.r#type != that.type {
			return false;
		}
		return true;
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = if self.r#type != null { self.r#type.hashCode() } else { 0 };
		result = 31 * result + (if self.bounded_type != null { self.bounded_type.hashCode() } else { 0 });
		return result;
	}

	pub fn describe(&self) -> String {
		if self.r#type == null {
			return "?";
		}
		if self.r#type == crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Super {
			return "? super " + self.bounded_type.describe();
		}
		if self.r#type == crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends {
			return "? extends " + self.bounded_type.describe();
		}
		return Err(UnsupportedOperationException::new());
	}

	pub fn is_super(&self) -> bool {
		return self.r#type == crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Super;
	}

	pub fn is_extends(&self) -> bool {
		return self.r#type == crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends;
	}

	pub fn is_bounded(&self) -> bool {
		return self.is_super() || self.is_extends();
	}

	pub fn get_bounded_type(&self) -> ResolvedType {
		if self.bounded_type == null {
			return Err(IllegalStateException::new());
		}
		return self.bounded_type;
	}

	pub fn is_assignable_by(&self, other: &ResolvedType) -> bool {
		if self.bounded_type == null {
			// other.asReferenceType().getQualifiedName().equals(Object.class.getCanonicalName());
			return false;
		}
		if self.r#type == crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Super {
			return self.bounded_type.is_assignable_by(other);
		}
		if self.r#type == crate::com::github::javaparser::resolution::types::resolved_wildcard::BoundType::Extends {
			return false;
		}
		return Err(RuntimeException::new());
	}

	pub fn replace_type_variables(&self, tp_to_replace: &ResolvedTypeParameterDeclaration, replaced: &ResolvedType, inferred_types: &Map) -> ResolvedType {
		if replaced == null {
			return Err(IllegalArgumentException::new());
		}
		if self.bounded_type == null {
			return self;
		}
		let bounded_type_replaced: ResolvedType = self.bounded_type.replace_type_variables(tp_to_replace, replaced, inferred_types);
		if bounded_type_replaced == null {
			return Err(RuntimeException::new());
		}
		if bounded_type_replaced != self.bounded_type {
			return ResolvedWildcard::new(self.r#type, bounded_type_replaced);
		}
		return self;
	}

	pub fn mention(&self, type_parameters: &List) -> bool {
		return self.bounded_type != null && self.bounded_type.mention(type_parameters)?;
	}

	pub fn is_upper_bounded(&self) -> bool {
		return self.is_extends();
	}

	pub fn is_lower_bounded(&self) -> bool {
		return self.is_super();
	}

	/*
	     * Returns the bounded resolved type.
	     */
	pub fn solve_generic_types(&self, context: &Context) -> ResolvedType {
		if self.is_extends() || self.is_super() {
			let bound_resolved: ResolvedType = self.get_bounded_type()?.solve_generic_types(context);
			if self.is_extends() {
				return ResolvedWildcard::extends_bound(bound_resolved);
			}
			return ResolvedWildcard::super_bound(bound_resolved);
		}
		return self;
	}

	//
	// Erasure
	//
	// The erasure of a type variable (§4.4) is the erasure of its leftmost bound.
	// This method returns null if no bound is declared. This is probably a limitation.
	//
	pub fn erasure(&self) -> ResolvedType {
		return self.bounded_type;
	}
}

impl ResolvedType for ResolvedWildcard {}

pub static UNBOUNDED: ResolvedWildcard = ResolvedWildcard::new(null, null);

pub enum BoundType {
	Super,
	Extends
}