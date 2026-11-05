use java::lang::annotation::Annotation;
use java::lang::reflect::Method;
use java::util::Arrays;
use crate::org::apache::commons::lang3::builder::to_string_builder::ToStringBuilder;
use crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle;
use crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException;

/// Helper methods for working with {@link Annotation} instances.
/// <p>This class contains various utility methods that make working with
/// annotations simpler.</p>
/// <p>{@link Annotation} instances are always proxy objects; unfortunately
/// dynamic proxies cannot be depended upon to know how to implement certain
/// methods in the same manner as would be done by "natural" {@link Annotation}s.
/// The methods presented in this class can be used to avoid that possibility. It
/// is of course also possible for dynamic proxies to actually delegate their
/// e.g. {@link Annotation#equals(Object)}/{@link Annotation#hashCode()}/
/// {@link Annotation#toString()} implementations to {@link AnnotationUtils}.</p>
/// <p>#ThreadSafe#</p>
/// @since 3.0
pub struct AnnotationUtils;

impl AnnotationUtils {
	/// Helper method for comparing two arrays of annotations.
	/// @param a1 the first array
	/// @param a2 the second array
	/// @return a flag whether these arrays are equal
	fn annotation_array_member_equals(a1: &[java::lang::annotation::Annotation], a2: &[java::lang::annotation::Annotation]) -> bool {
		if a1.length != a2.length {
			return false;
		}
		for i in 0..a1.length {
			if !crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::equals(a1[i], a2[i]) {
				return false;
			}
		}
		return true;
	}

	/// Helper method for comparing two objects of an array type.
	/// @param componentType the component type of the array
	/// @param o1 the first object
	/// @param o2 the second object
	/// @return a flag whether these objects are equal
	fn array_member_equals(component_type: &java::lang::Class, o1: &java::lang::Object, o2: &java::lang::Object) -> bool {
		if component_type.isAnnotation() {
			return crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::annotation_array_member_equals(o1 as [Annotation; _], o2 as [Annotation; _]);
		}
		if component_type.equals(Byte::TYPE) {
			return Arrays::equals(o1 as [i8; _], o2 as [i8; _]);
		}
		if component_type.equals(Short::TYPE) {
			return Arrays::equals(o1 as [i16; _], o2 as [i16; _]);
		}
		if component_type.equals(Integer::TYPE) {
			return Arrays::equals(o1 as [i32; _], o2 as [i32; _]);
		}
		if component_type.equals(Character::TYPE) {
			return Arrays::equals(o1 as [char; _], o2 as [char; _]);
		}
		if component_type.equals(Long::TYPE) {
			return Arrays::equals(o1 as [i64; _], o2 as [i64; _]);
		}
		if component_type.equals(Float::TYPE) {
			return Arrays::equals(o1 as [f32; _], o2 as [f32; _]);
		}
		if component_type.equals(Double::TYPE) {
			return Arrays::equals(o1 as [f64; _], o2 as [f64; _]);
		}
		if component_type.equals(Boolean::TYPE) {
			return Arrays::equals(o1 as [bool; _], o2 as [bool; _]);
		}
		return Arrays::equals(o1 as [Object; _], o2 as [Object; _]);
	}

	/// Helper method for generating a hash code for an array.
	/// @param componentType the component type of the array
	/// @param o the array
	/// @return a hash code for the specified array
	fn array_member_hash(component_type: &java::lang::Class, o: &java::lang::Object) -> i32 {
		if component_type.equals(Byte::TYPE) {
			return Arrays::hashCode(o as [i8; _]);
		}
		if component_type.equals(Short::TYPE) {
			return Arrays::hashCode(o as [i16; _]);
		}
		if component_type.equals(Integer::TYPE) {
			return Arrays::hash_code(o as [i32; _]);
		}
		if component_type.equals(Character::TYPE) {
			return Arrays::hashCode(o as [char; _]);
		}
		if component_type.equals(Long::TYPE) {
			return Arrays::hashCode(o as [i64; _]);
		}
		if component_type.equals(Float::TYPE) {
			return Arrays::hash_code(o as [f32; _]);
		}
		if component_type.equals(Double::TYPE) {
			return Arrays::hashCode(o as [f64; _]);
		}
		if component_type.equals(Boolean::TYPE) {
			return Arrays::hashCode(o as [bool; _]);
		}
		return Arrays::hashCode(o as [Object; _]);
	}

	/// Checks if two annotations are equal using the criteria for equality
	/// presented in the {@link Annotation#equals(Object)} API docs.
	/// @param a1 the first Annotation to compare, {@code null} returns
	/// {@code false} unless both are {@code null}
	/// @param a2 the second Annotation to compare, {@code null} returns
	/// {@code false} unless both are {@code null}
	/// @return {@code true} if the two annotations are {@code equal} or both
	/// {@code null}
	pub fn equals(a1: &java::lang::annotation::Annotation, a2: &java::lang::annotation::Annotation) -> bool {
		if a1 == a2 {
			return true;
		}
		if a1 == null || a2 == null {
			return false;
		}
		/* final */ let type1: Class = a1.annotationType();
		/* final */ let type2: Class = a2.annotationType();
		Validate::not_null(type1, "Annotation %s with null annotationType()", a1);
		Validate::not_null(type2, "Annotation %s with null annotationType()", a2);
		if !type1.equals(type2) {
			return false;
		}
		let r0 = 'try0: {
			for /* final */ m in type1.getDeclaredMethods() {
				if m.getParameterTypes().length == 0 && crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::is_valid_annotation_member_type(&m.getReturnType()) {
					/* final */ let v1: Object = m.invoke(a1);
					/* final */ let v2: Object = m.invoke(a2);
					if !crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::member_equals(&m.getReturnType(), v1, v2) {
						return false;
					}
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<ReflectiveOperationException>(ex) => {
				return false;
			},
			Err(_) => {
				return false;
			},
			Ok(_) => (),
		}
		return true;
	}

	/// Generate a hash code for the given annotation using the algorithm
	/// presented in the {@link Annotation#hashCode()} API docs.
	/// @param a the Annotation for a hash code calculation is desired, not
	/// {@code null}
	/// @return the calculated hash code
	/// @throws RuntimeException if an {@link Exception} is encountered during
	/// annotation member access
	/// @throws IllegalStateException if an annotation method invocation returns
	/// {@code null}
	pub fn hash_code(a: &java::lang::annotation::Annotation) -> i32 {
		let mut result: i32 = 0;
		/* final */ let r#type: Class = a.annotationType();
		for /* final */ m in r#type.getDeclaredMethods() {
			let r0 = 'try0: {
				/* final */ let value: Object = m.invoke(a);
				if value == null {
					break 'try0 Err(IllegalStateException::new(&String::format("Annotation method %s returned null", m)));
				}
				result += crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::hash_member(&m.getName(), value);
				break 'try0 Ok(());
			};
			match r0 {
				Err(ex) if java::lang::instance_of::<ReflectiveOperationException>(ex) => {
					return Err(UncheckedException::new(ex));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		return result;
	}

	//besides modularity, this has the advantage of autoboxing primitives:
	/// Helper method for generating a hash code for a member of an annotation.
	/// @param name the name of the member
	/// @param value the value of the member
	/// @return a hash code for this member
	fn hash_member(name: &java::lang::String, value: &java::lang::Object) -> i32 {
		/* final */ let part1: i32 = name.hashCode() * 127;
		if ObjectUtils::is_array(value) {
			return part1 ^ crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::array_member_hash(&value.getClass().getComponentType(), value);
		}
		if java::lang::instance_of::<Annotation>(value) {
			return part1 ^ crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::hash_code(value as Annotation)?;
		}
		return part1 ^ value.hashCode();
	}

	/// Checks if the specified type is permitted as an annotation member.
	/// <p>The Java language specification only permits certain types to be used
	/// in annotations. These include {@link String}, {@link Class}, primitive
	/// types, {@link Annotation}, {@link Enum}, and single-dimensional arrays of
	/// these types.</p>
	/// @param type the type to check, {@code null}
	/// @return {@code true} if the type is a valid type to use in an annotation
	pub fn is_valid_annotation_member_type(r#type: &mut java::lang::Class) -> bool {
		if r#type == null {
			return false;
		}
		if r#type.isArray() {
			r#type = r#type.getComponentType();
		}
		return r#type.isPrimitive() || r#type.isEnum() || r#type.isAnnotation() || java::lang::class_of::<String>().equals(r#type) || java::lang::class_of::<Class>().equals(r#type);
	}

	/// Helper method for checking whether two objects of the given type are
	/// equal. This method is used to compare the parameters of two annotation
	/// instances.
	/// @param type the type of the objects to be compared
	/// @param o1 the first object
	/// @param o2 the second object
	/// @return a flag whether these objects are equal
	fn member_equals(r#type: &java::lang::Class, o1: &java::lang::Object, o2: &java::lang::Object) -> bool {
		if o1 == o2 {
			return true;
		}
		if o1 == null || o2 == null {
			return false;
		}
		if r#type.isArray() {
			return crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::array_member_equals(&r#type.getComponentType(), o1, o2);
		}
		if r#type.isAnnotation() {
			return crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils::equals(o1 as Annotation, o2 as Annotation);
		}
		return o1.equals(o2);
	}

	/// Generate a string representation of an Annotation, as suggested by
	/// {@link Annotation#toString()}.
	/// @param a the annotation of which a string representation is desired
	/// @return the standard string representation of an annotation, not
	/// {@code null}
	pub fn to_string(a: &java::lang::annotation::Annotation) -> java::lang::String {
		/* final */ let builder: ToStringBuilder = ToStringBuilder::new(a, crate::org::apache::commons::lang3::annotation_utils::TO_STRING_STYLE);
		for /* final */ m in a.annotationType().getDeclaredMethods() {
			if m.getParameterTypes().length > 0 {
				// what?
				continue;
			}
			let r0 = 'try0: {
				builder.append(&m.getName(), &m.invoke(a));
				break 'try0 Ok(());
			};
			match r0 {
				Err(ex) if java::lang::instance_of::<ReflectiveOperationException>(ex) => {
					break 'try0 Err(UncheckedException::new(ex));
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		return builder.build();
	}

	pub fn new() -> crate::org::apache::commons::lang3::annotation_utils::AnnotationUtils {
		let mut self_ = AnnotationUtils;
	// empty
		self_
	}
}

static TO_STRING_STYLE: crate::org::apache::commons::lang3::builder::to_string_style::ToStringStyle = Anon::new();