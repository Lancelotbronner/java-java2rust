use java::net::URL;
use java::net::URLClassLoader;
use java::util::Arrays;
use java::util::Objects;

/// Helps work with {@link ClassLoader}.
/// @since 3.10
pub struct ClassLoaderUtils;

impl ClassLoaderUtils {
	/// Gets the system class loader's URLs, if any.
	/// @return the system class loader's URLs, if any.
	/// @since 3.13.0
	pub fn get_system_u_r_ls() -> &[java::net::URL] {
		return crate::org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils::get_u_r_ls(&ClassLoader::getSystemClassLoader());
	}

	/// Gets the current thread's context class loader's URLs, if any.
	/// @return the current thread's context class loader's URLs, if any.
	/// @since 3.13.0
	pub fn get_thread_u_r_ls() -> &[java::net::URL] {
		return crate::org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils::get_u_r_ls(&Thread::currentThread().getContextClassLoader());
	}

	fn get_u_r_ls(cl: &java::lang::ClassLoader) -> &[java::net::URL] {
		return if java::lang::instance_of::<URLClassLoader>(cl) { (cl as URLClassLoader).getURLs() } else { crate::org::apache::commons::lang3::class_loader_utils::EMPTY_URL_ARRAY };
	}

	/// Converts the given class loader to a String calling {@link #toString(URLClassLoader)}.
	/// @param classLoader to URLClassLoader to convert.
	/// @return the formatted string.
	pub fn to_string(class_loader: &java::lang::ClassLoader) -> java::lang::String {
		if java::lang::instance_of::<URLClassLoader>(class_loader) {
			return crate::org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils::to_string(class_loader as URLClassLoader);
		}
		return Objects::toString(class_loader);
	}

	/// Converts the given URLClassLoader to a String in the format {@code "URLClassLoader.toString() + [URL1, URL2, ...]"}.
	/// @param classLoader to URLClassLoader to convert.
	/// @return the formatted string.
	pub fn to_string(class_loader: &java::net::URLClassLoader) -> java::lang::String {
		return if class_loader != null { class_loader + Arrays::toString(&class_loader.getURLs()) } else { "null" };
	}

	pub fn new() -> crate::org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils {
		let mut self_ = ClassLoaderUtils;
	// empty
		self_
	}
}

static EMPTY_URL_ARRAY: &[java::net::URL] = ;