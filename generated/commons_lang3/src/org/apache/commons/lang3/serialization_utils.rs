use java::io::ByteArrayInputStream;
use java::io::ByteArrayOutputStream;
use java::io::IOException;
use java::io::InputStream;
use java::io::ObjectInputStream;
use java::io::ObjectOutputStream;
use java::io::ObjectStreamClass;
use java::io::OutputStream;
use java::io::Serializable;
use java::util::Objects;

/// Assists with the serialization process and performs additional functionality based
/// on serialization.
/// <ul>
/// <li>Deep clone using serialization
/// <li>Serialize managing finally and IOException
/// <li>Deserialize managing finally and IOException
/// </ul>
/// <p>This class throws exceptions for invalid {@code null} inputs.
/// Each method documents its behavior in more detail.</p>
/// <p>#ThreadSafe#</p>
/// @since 1.0
pub struct SerializationUtils;

impl SerializationUtils {
	/// Deep clones an {@link Object} using serialization.
	/// <p>This is many times slower than writing clone methods by hand
	/// on all objects in your object graph. However, for complex object
	/// graphs, or for those that don't support deep cloning this can
	/// be a simple alternative implementation. Of course all the objects
	/// must be {@link Serializable}.</p>
	/// @param <T> the type of the object involved.
	/// @param object  the {@link Serializable} object to clone.
	/// @return the cloned object.
	/// @throws SerializationException (runtime) if the serialization fails.
	pub fn clone<T: java::io::Serializable>(object: T) -> T {
		if object == null {
			unimplemented!();
		}
		/* final */ let bais: ByteArrayInputStream = ByteArrayInputStream::new(&crate::org::apache::commons::lang3::serialization_utils::SerializationUtils::serialize(object));
		/* final */ let cls: Class = ObjectUtils::get_class(object);
		let r0 = 'try0: {
			{ let r#in: ClassLoaderAwareObjectInputStream = ClassLoaderAwareObjectInputStream::new(bais, &cls.getClassLoader()); // same type as the original serialized object
			return r#in.readObject() as T; }
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<ClassNotFoundException>(ex) || java::lang::instance_of::<IOException>(ex) => {
				break 'try0 Err(SerializationException::new(&String::format("%s while reading cloned object data", &ex.getClass().getSimpleName()), ex));
			},
			Err(_) => (),
			Ok(_) => {
				// same type as the original serialized object
				return r#in.readObject() as T;
			}
		}
	}

	/// Deserializes a single {@link Object} from an array of bytes.
	/// <p>
	/// If the call site incorrectly types the return value, a {@link ClassCastException} is thrown from the call site.
	/// Without Generics in this declaration, the call site must type cast and can cause the same ClassCastException.
	/// Note that in both cases, the ClassCastException is in the call site, not in this method.
	/// </p>
	/// @param <T>  the object type to be deserialized.
	/// @param objectData
	/// the serialized object, must not be null.
	/// @return the deserialized object.
	/// @throws NullPointerException if {@code objectData} is {@code null}.
	/// @throws SerializationException (runtime) if the serialization fails.
	pub fn deserialize<T>(object_data: &[i8]) -> T {
		Objects::requireNonNull(object_data, "objectData");
		return crate::org::apache::commons::lang3::serialization_utils::SerializationUtils::deserialize(ByteArrayInputStream::new(object_data))?;
	}

	/// Deserializes an {@link Object} from the specified stream.
	/// <p>
	/// The stream will be closed once the object is written. This avoids the need for a finally clause, and maybe also
	/// exception handling, in the application code.
	/// </p>
	/// <p>
	/// The stream passed in is not buffered internally within this method. This is the responsibility of your
	/// application if desired.
	/// </p>
	/// <p>
	/// If the call site incorrectly types the return value, a {@link ClassCastException} is thrown from the call site.
	/// Without Generics in this declaration, the call site must type cast and can cause the same ClassCastException.
	/// Note that in both cases, the ClassCastException is in the call site, not in this method.
	/// </p>
	/// @param <T>  the object type to be deserialized.
	/// @param inputStream
	/// the serialized object input stream, must not be null.
	/// @return the deserialized object.
	/// @throws NullPointerException if {@code inputStream} is {@code null}.
	/// @throws SerializationException (runtime) if the serialization fails.
	pub fn deserialize<T>(input_stream: &java::io::InputStream) -> T {
		Objects::requireNonNull(input_stream, "inputStream");
		let r0 = 'try0: {
			{ let r#in: ObjectInputStream = ObjectInputStream::new(input_stream); /* final */ let obj: T = r#in.readObject() as T;
			return obj; }
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<ClassNotFoundException>(ex) || java::lang::instance_of::<IOException>(ex) || java::lang::instance_of::<NegativeArraySizeException>(ex) => {
				break 'try0 Err(SerializationException::new(ex));
			},
			Err(_) => (),
			Ok(_) => {
				return obj;
			}
		}
	}

	/// Performs a serialization roundtrip. Serializes and deserializes the given object, great for testing objects that
	/// implement {@link Serializable}.
	/// @param <T>
	/// the type of the object involved.
	/// @param obj
	/// the object to roundtrip.
	/// @return the serialized and deserialized object.
	/// @since 3.3
	pub fn roundtrip<T: java::io::Serializable>(obj: T) -> T {
		return crate::org::apache::commons::lang3::serialization_utils::SerializationUtils::deserialize(&crate::org::apache::commons::lang3::serialization_utils::SerializationUtils::serialize(obj))? as T;
	}

	/// Serializes an {@link Object} to a byte array for
	/// storage/serialization.
	/// @param obj  the object to serialize to bytes.
	/// @return a byte[] with the converted Serializable.
	/// @throws SerializationException (runtime) if the serialization fails.
	pub fn serialize(obj: &java::io::Serializable) -> &[i8] {
		/* final */ let baos: ByteArrayOutputStream = ByteArrayOutputStream::new(512);
		crate::org::apache::commons::lang3::serialization_utils::SerializationUtils::serialize(obj, baos)?;
		return baos.toByteArray();
	}

	/// Serializes an {@link Object} to the specified stream.
	/// <p>The stream will be closed once the object is written.
	/// This avoids the need for a finally clause, and maybe also exception
	/// handling, in the application code.</p>
	/// <p>The stream passed in is not buffered internally within this method.
	/// This is the responsibility of your application if desired.</p>
	/// @param obj  the object to serialize to bytes, may be null.
	/// @param outputStream  the stream to write to, must not be null.
	/// @throws NullPointerException if {@code outputStream} is {@code null}.
	/// @throws SerializationException (runtime) if the serialization fails.
	pub fn serialize(obj: &java::io::Serializable, output_stream: &java::io::OutputStream) /* thrown(org.apache.commons.lang3.SerializationException) */ {
		Objects::requireNonNull(output_stream, "outputStream");
		let r0 = 'try0: {
			{ let out: ObjectOutputStream = ObjectOutputStream::new(output_stream); out.writeObject(obj); }
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<IOException>(ex) => {
				break 'try0 Err(SerializationException::new(ex));
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	pub fn new() -> crate::org::apache::commons::lang3::serialization_utils::SerializationUtils {
		let mut self_ = SerializationUtils;
	// empty
		self_
	}
}

/// Custom specialization of the standard JDK {@link ObjectInputStream}
/// that uses a custom  {@link ClassLoader} to resolve a class.
/// If the specified {@link ClassLoader} is not able to resolve the class,
/// the context classloader of the current thread will be used.
/// This way, the standard deserialization work also in web-application
/// containers and application servers, no matter in which of the
/// {@link ClassLoader} the particular class that encapsulates
/// serialization/deserialization lives.
/// <p>For more in-depth information about the problem for which this
/// class here is a workaround, see the JIRA issue LANG-626.</p>
struct ClassLoaderAwareObjectInputStream {
	base: java::io::ObjectInputStream,
	class_loader: java::lang::ClassLoader,
}

impl ClassLoaderAwareObjectInputStream {
	fn new(r#in: &java::io::InputStream, class_loader: &java::lang::ClassLoader) /* thrown(java.io.IOException) */ -> crate::org::apache::commons::lang3::serialization_utils::ClassLoaderAwareObjectInputStream {
		let mut self_ = ClassLoaderAwareObjectInputStream {
			base: ObjectInputStream::new(r#in),
			class_loader: null,
		};

		self_.classLoader = class_loader;
		self_
	}

	/// Overridden version that uses the parameterized {@link ClassLoader} or the {@link ClassLoader}
	/// of the current {@link Thread} to resolve the class.
	/// @param desc An instance of class {@link ObjectStreamClass}.
	/// @return A {@link Class} object corresponding to {@code desc}.
	/// @throws IOException Any of the usual Input/Output exceptions.
	/// @throws ClassNotFoundException If class of a serialized object cannot be found.
	fn resolve_class(&self, desc: &java::io::ObjectStreamClass) -> java::lang::Class {
		/* final */ let name: String = desc.getName();
		let r0 = 'try0: {
			return Class::forName(name, false, self.class_loader);
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<ClassNotFoundException>(ex) => {
				let r1 = 'try1: {
					return Class::forName(name, false, &Thread::currentThread().getContextClassLoader());
					break 'try1 Ok(());
				};
				match r1 {
					Err(cnfe) if java::lang::instance_of::<ClassNotFoundException>(cnfe) => {
						/* final */ let cls: Class = ClassUtils::get_primitive_class(name);
						if cls != null {
							return cls;
						}
						break 'try1 Err(cnfe);
					},
					Err(_) => (),
					Ok(_) => {
						return Class::forName(name, false, &Thread::currentThread().getContextClassLoader());
					}
				}
			},
			Err(_) => (),
			Ok(_) => {
				return Class::forName(name, false, self.class_loader);
			}
		}
	}
}

impl java::io::Closeable for ClassLoaderAwareObjectInputStream {}

impl java::lang::AutoCloseable for ClassLoaderAwareObjectInputStream {}

impl java::io::ObjectInput for ClassLoaderAwareObjectInputStream {}

impl java::io::DataInput for ClassLoaderAwareObjectInputStream {}

impl java::io::ObjectStreamConstants for ClassLoaderAwareObjectInputStream {}