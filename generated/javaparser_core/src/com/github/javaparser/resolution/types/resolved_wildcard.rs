use crate::com::github::javaparser::resolution::Context;
use crate::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use java::util::List;
use java::util::Map;

/// A wildcard can be:
/// - unbounded (?)
/// - have a lower bound (? super Number)
/// - have an upper bound (? extends Number)
/// It is not possible to have both a lower and an upper bound at the same time.
/// @author Federico Tomassetti
pub struct ResolvedWildcard {
	type_: BoundType,
	bounded_type: com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl ResolvedWildcard {
	pub static UNBOUNDED: com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard = ResolvedWildcard::new(null, null);

	fn new(type_: &BoundType, bounded_type: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) /* thrown(java.lang.IllegalArgumentException) */ -> com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard {
		if type_ == null && bounded_type != null {
			return Err(IllegalArgumentException::new());
		}
		if type_ != null && bounded_type == null {
			return Err(IllegalArgumentException::new());
		}
		self.type = type_;
		self.boundedType = bounded_type;
	}

	pub fn super_bound(type_: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard {
		return ResolvedWildcard::new(BoundType::SUPER, type_);
	}

	pub fn extends_bound(type_: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard {
		return ResolvedWildcard::new(BoundType::EXTENDS, type_);
	}

	pub fn to_string(&self) -> String {
		return format!("WildcardUsage{type={a0 = self.type_}, boundedType={a1 = self.bounded_type}{a2 = '}'}");
	}

	pub fn is_wildcard(&self) -> bool {
		return true;
	}

	pub fn as_wildcard(&self) -> com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard {
		return self;
	}

	pub fn equals(&self, o: ()) -> bool {
		if self == o {
			return true;
		}
		if !(o instanceof ResolvedWildcard) {
			return false;
		}
		let that: ResolvedWildcard = o as ResolvedWildcard;
		if if self.bounded_type != null { !self.bounded_type.equals(that.boundedType) } else { that.boundedType != null } {
			return false;
		}
		if self.type_ != that.type {
			return false;
		}
		return true;
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = if self.type_ != null { self.type_.hashCode() } else { 0 };
		result = 31 * result + (if self.bounded_type != null { self.bounded_type.hashCode() } else { 0 });
		return result;
	}

	pub fn describe(&self) -> String {
		if self.type_ == null {
			return "?";
		}
		if self.type_ == BoundType::SUPER {
			return format!("? super {a0 = self.bounded_type.describe()}");
		}
		if self.type_ == BoundType::EXTENDS {
			return format!("? extends {a0 = self.bounded_type.describe()}");
		}
		return Err(UnsupportedOperationException::new());
	}

	pub fn is_super(&self) -> bool {
		return self.type_ == BoundType::SUPER;
	}

	pub fn is_extends(&self) -> bool {
		return self.type_ == BoundType::EXTENDS;
	}

	pub fn is_bounded(&self) -> bool {
		return self.is_super() || self.is_extends();
	}

	pub fn get_bounded_type(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if self.bounded_type == null {
			return Err(IllegalStateException::new());
		}
		return self.bounded_type;
	}

	pub fn is_assignable_by(&self, other: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if self.bounded_type == null {
			// other.asReferenceType().getQualifiedName().equals(Object.class.getCanonicalName());
			return false;
		}
		if self.type_ == BoundType::SUPER {
			return self.bounded_type.is_assignable_by(other);
		}
		if self.type_ == BoundType::EXTENDS {
			return false;
		}
		return Err(RuntimeException::new());
	}

	pub fn replace_type_variables(&self, tp_to_replace: &com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, replaced: &com::github::javaparser::resolution::types::resolved_type::ResolvedType, inferred_types: HashMap<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, com::github::javaparser::resolution::types::resolved_type::ResolvedType>) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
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
			return ResolvedWildcard::new(self.type_, bounded_type_replaced);
		}
		return self;
	}

	pub fn mention(&self, type_parameters: Vec<com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration>) -> bool {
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
	pub fn solve_generic_types(&self, context: &com::github::javaparser::resolution::context::Context) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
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
	pub fn erasure(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.bounded_type;
	}
}

impl com::github::javaparser::resolution::types::resolved_type::ResolvedType for ResolvedWildcard {}

pub enum BoundType {
	Super,
	Extends
}