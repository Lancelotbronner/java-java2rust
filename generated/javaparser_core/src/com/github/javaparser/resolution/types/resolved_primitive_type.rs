use crate::com::github::javaparser::utils::type_utils::TypeUtils;
use java::util::Arrays;
use java::util::Collections;
use java::util::List;
use java::util::Optional;

/// @author Federico Tomassetti
pub enum ResolvedPrimitiveType {
	Byte,
	Short,
	Char,
	Int,
	Long,
	Boolean,
	Float,
	Double
}

impl ResolvedPrimitiveType {
	pub fn name(self) -> java::lang::String {
		match self {
			ResolvedPrimitiveType::Byte => "byte",
			ResolvedPrimitiveType::Short => "short",
			ResolvedPrimitiveType::Char => "char",
			ResolvedPrimitiveType::Int => "int",
			ResolvedPrimitiveType::Long => "long",
			ResolvedPrimitiveType::Boolean => "boolean",
			ResolvedPrimitiveType::Float => "float",
			ResolvedPrimitiveType::Double => "double",
		}
	}

	pub fn box_type_class(self) -> java::lang::Class {
		match self {
			ResolvedPrimitiveType::Byte => java::lang::class_of::<Byte>(),
			ResolvedPrimitiveType::Short => java::lang::class_of::<Short>(),
			ResolvedPrimitiveType::Char => java::lang::class_of::<Character>(),
			ResolvedPrimitiveType::Int => java::lang::class_of::<Integer>(),
			ResolvedPrimitiveType::Long => java::lang::class_of::<Long>(),
			ResolvedPrimitiveType::Boolean => java::lang::class_of::<Boolean>(),
			ResolvedPrimitiveType::Float => java::lang::class_of::<Float>(),
			ResolvedPrimitiveType::Double => java::lang::class_of::<Double>(),
		}
	}

	pub fn promotion_types(self) -> java::util::List {
		match self {
			ResolvedPrimitiveType::Byte => Collections::emptyList(),
			ResolvedPrimitiveType::Short => Collections::singletonList(ResolvedPrimitiveType::Byte),
			ResolvedPrimitiveType::Char => Collections::emptyList(),
			ResolvedPrimitiveType::Int => Arrays::asList(ResolvedPrimitiveType::Byte, ResolvedPrimitiveType::Short, ResolvedPrimitiveType::Char),
			ResolvedPrimitiveType::Long => Arrays::asList(ResolvedPrimitiveType::Byte, ResolvedPrimitiveType::Short, ResolvedPrimitiveType::Int, ResolvedPrimitiveType::Char),
			ResolvedPrimitiveType::Boolean => Collections::emptyList(),
			ResolvedPrimitiveType::Float => Arrays::asList(ResolvedPrimitiveType::Long, ResolvedPrimitiveType::Int, ResolvedPrimitiveType::Short, ResolvedPrimitiveType::Byte, ResolvedPrimitiveType::Char),
			ResolvedPrimitiveType::Double => Arrays::asList(ResolvedPrimitiveType::Float, ResolvedPrimitiveType::Long, ResolvedPrimitiveType::Int, ResolvedPrimitiveType::Short, ResolvedPrimitiveType::Byte, ResolvedPrimitiveType::Char),
		}
	}

	// /
	// / Fields
	pub fn by_name(name: &mut java::lang::String) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		name = name.toLowerCase();
		for ptu in crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::values() {
			if ptu.describe().equals(name) {
				return ptu;
			}
		}
		return Err(IllegalArgumentException::new("Name " + name));
	}

	/*
	     * Returns true if the specified type is a boxed type of a primitive type.
	     */
	pub fn is_box_type(r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if !r#type.is_reference_type() {
			return false;
		}
		let q_name: String = r#type.as_reference_type()?.get_qualified_name();
		for ptu in crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::values() {
			if ptu.get_box_type_q_name().equals(q_name) {
				return true;
			}
		}
		return false;
	}

	/*
	     * Returns the primitive type corresponding to the specified boxed type canonical name.
	     */
	pub fn by_box_type_q_name(q_name: &java::lang::String) -> java::util::Optional {
		for ptu in crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::values() {
			if ptu.get_box_type_q_name().equals(q_name) {
				return Optional::of(ptu);
			}
		}
		return Optional::empty();
	}

	/*
	     * Returns an array containing all numeric types
	     */
	pub fn get_numeric_primitive_types() -> &[crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType] {
		return &[ResolvedPrimitiveType::Byte, ResolvedPrimitiveType::Short, ResolvedPrimitiveType::Int, ResolvedPrimitiveType::Long, ResolvedPrimitiveType::Float, ResolvedPrimitiveType::Double, ResolvedPrimitiveType::Char];
	}

	pub fn to_string(&self) -> java::lang::String {
		return "PrimitiveTypeUsage{" + "name='" + self.name + '\'' + '}';
	}

	pub fn as_primitive(&self) -> crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType {
		return self;
	}

	pub fn is_array(&self) -> bool {
		return false;
	}

	pub fn is_primitive(&self) -> bool {
		return true;
	}

	pub fn is_reference_type(&self) -> bool {
		return false;
	}

	pub fn describe(&self) -> java::lang::String {
		return self.name;
	}

	pub fn is_type_variable(&self) -> bool {
		return false;
	}

	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if other.is_primitive() {
			return self == other || self.promotion_types.contains(other);
		}
		if other.is_reference_type() {
			if other.as_reference_type()?.get_qualified_name().equals(&self.get_box_type_q_name()) {
				return true;
			}
			for promotion in self.promotion_types {
				if other.as_reference_type()?.get_qualified_name().equals(&promotion.get_box_type_q_name()) {
					return true;
				}
			}
			return false;
		}
		return other.is_constraint() && self.is_assignable_by(&other.as_constraint_type()?.get_bound())?;
	}

	pub fn get_box_type_q_name(&self) -> java::lang::String {
		return self.box_type_class.getCanonicalName();
	}

	/*
	     * Returns the boxed class of the primitive type.
	     */
	pub fn get_box_type_class(&self) -> java::lang::Class {
		return self.box_type_class;
	}

	pub fn is_numeric(&self) -> bool {
		return Arrays::asList(&crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::get_numeric_primitive_types()).contains(self);
	}

	/// Is this a boolean type?
	pub fn is_boolean(&self) -> bool {
		return self == ResolvedPrimitiveType::Boolean;
	}

	/*
	     * Binary primitive promotion (see https://docs.oracle.com/javase/specs/jls/se7/html/jls-5.html#jls-5.6.2)
	     * If any operand is of a reference type, it is subjected to unboxing conversion (§5.1.8).
	     */
	pub fn bnp(&self, other: &crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType) -> crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType {
		if self == crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Double || other == crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Double {
			return crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Double;
		// Otherwise, if either operand is of type float, the other is converted to float.
		}
		if self == crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Float || other == crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Float {
			return crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Float;
		// Otherwise, if either operand is of type long, the other is converted to long.
		}
		if self == crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Long || other == crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Long {
			return crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Long;
		}
		// Otherwise, both operands are converted to type int.
		return crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int;
	}

	/*
	     * Unary primitive promotion (see https://docs.oracle.com/javase/specs/jls/se9/html/jls-5.html#jls-5.6.1)
	     */
	pub fn unp(r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let is_unboxable: bool = r#type.is_reference_type() && r#type.as_reference_type()?.is_unboxable();
		// conversion (§5.1.1).
		if is_unboxable && r#type.as_reference_type()?.to_unboxed_type().get().r#in(&[crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Byte, crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short, crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Char, crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int]) {
			return crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int;
		}
		// conversion (§5.1.8).
		if is_unboxable && r#type.as_reference_type()?.to_unboxed_type().get().r#in(&[crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Long, crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Float, crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Double]) {
			return r#type.as_reference_type()?.to_unboxed_type().get();
		}
		// by a widening primitive conversion (§5.1.2).
		if r#type.is_primitive() && r#type.as_primitive()?.r#in(&[crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Byte, crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Char, crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Short]) {
			return crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType::Int;
		}
		// Otherwise, a unary numeric operand remains as is and is not converted.
		return r#type;
	}

	/*
	     * Verify if the ResolvedPrimitiveType is in the list of ResolvedPrimitiveType
	     */
	pub fn r#in(&self, types: &[crate::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType]) -> bool {
		return Arrays::stream(types).anyMatch(|r#type| self == r#type);
	}

	pub fn to_descriptor(&self) -> java::lang::String {
		return TypeUtils::get_primitive_type_descriptor(self.box_type_class);
	}
}