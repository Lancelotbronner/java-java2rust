use java::lang::reflect::Type;
use java::lang::reflect::TypeVariable;
use crate::org::apache::commons::lang3::validate::Validate;

/// Type literal comparable to {@code javax.enterprise.util.TypeLiteral},
/// made generally available outside the JEE context. Allows the passing around of
/// a "token" that represents a type in a typesafe manner, as opposed to
/// passing the (non-parameterized) {@link Type} object itself. Consider:
/// <p>
/// You might see such a typesafe API as:
/// <pre>{@code
/// class Typesafe {
/// <T> T obtain(Class<T> type, ...);
/// }
/// }
/// </pre>
/// Consumed in the manner of:
/// <pre>
/// Foo foo = typesafe.obtain(Foo.class, ...);
/// </pre>
/// Yet, you run into problems when you want to do this with a parameterized type:
/// <pre>{@code
/// List<String> listOfString = typesafe.obtain(List.class, ...); // could only give us a raw List
/// }</pre>
/// {@link java.lang.reflect.Type} might provide some value:
/// <pre>{@code
/// Type listOfStringType = ...; // firstly, how to obtain this? Doable, but not straightforward.
/// List<String> listOfString = (List<String>) typesafe.obtain(listOfStringType, ...); // nongeneric Type would necessitate a cast
/// }</pre>
/// The "type literal" concept was introduced to provide an alternative, i.e.:
/// <pre>{@code
/// class Typesafe {
/// <T> T obtain(TypeLiteral<T> type, ...);
/// }
/// }</pre>
/// Consuming code looks like:
/// <pre>{@code
/// List<String> listOfString = typesafe.obtain(new TypeLiteral<List<String>>() {}, ...);
/// }</pre>
/// <p>
/// This has the effect of "jumping up" a level to tie a {@link java.lang.reflect.Type}
/// to a type variable while simultaneously making it short work to obtain a
/// {@link Type} instance for any given type, inline.
/// </p>
/// <p>Additionally {@link TypeLiteral} implements the {@link Typed} interface which
/// is a generalization of this concept, and which may be implemented in custom classes.
/// It is suggested that APIs be defined in terms of the interface, in the following manner:
/// </p>
/// <pre>{@code
/// <T> T obtain(Typed<T> typed, ...);
/// }</pre>
/// @param <T> the type
/// @since 3.2
pub struct TypeLiteral<T> {
	value: java::lang::reflect::Type,
	to_string: java::lang::String,
}

impl<T> TypeLiteral {
	fn new() /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::reflect::type_literal::TypeLiteral {
		let mut self_ = TypeLiteral {
			value: null,
			to_string: null,
		};

		self_.value = Validate::not_null(&TypeUtils::get_type_arguments(&self_.getClass(), java::lang::class_of::<TypeLiteral>()).get(crate::org::apache::commons::lang3::reflect::type_literal::T), "%s does not assign type parameter %s", &self_.getClass(), &TypeUtils::to_long_string(crate::org::apache::commons::lang3::reflect::type_literal::T));
		self_.toString = String::format("%s<%s>", &java::lang::class_of::<TypeLiteral>().getSimpleName(), &TypeUtils::to_string(self_.value)?);
		self_
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if !(java::lang::instance_of::<TypeLiteral>(obj)) {
			return false;
		}
		/* final */ let other: TypeLiteral<?> = obj as TypeLiteral<?>;
		return TypeUtils::equals(self.value, other.value);
	}

	pub fn get_type(&self) -> java::lang::reflect::Type {
		return self.value;
	}

	pub fn hash_code(&self) -> i32 {
		return 37 << 4 | self.value.hashCode();
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.to_string;
	}
}

impl<T> crate::org::apache::commons::lang3::reflect::typed::Typed for TypeLiteral<T> {}

static T: java::lang::reflect::TypeVariable = java::lang::class_of::<TypeLiteral>().getTypeParameters()[0];