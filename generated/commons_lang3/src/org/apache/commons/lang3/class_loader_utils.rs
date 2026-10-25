use java::net::URL;
use java::net::URLClassLoader;
use java::util::Arrays;
use java::util::Objects;

/// Helps work with {@link ClassLoader}.
/// @since 3.10
pub struct ClassLoaderUtils;

impl ClassLoaderUtils {
	static EMPTY_URL_ARRAY: &[/* Java */ java::net::URL /**/] = ;

	/// Gets the system class loader's URLs, if any.
	/// @return the system class loader's URLs, if any.
	/// @since 3.13.0
	pub fn get_system_u_r_ls() -> &[/* Java */ java::net::URL /**/] {
		return org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils::get_u_r_ls(&ClassLoader::getSystemClassLoader());
	}

	/// Gets the current thread's context class loader's URLs, if any.
	/// @return the current thread's context class loader's URLs, if any.
	/// @since 3.13.0
	pub fn get_thread_u_r_ls() -> &[/* Java */ java::net::URL /**/] {
		return org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils::get_u_r_ls(&Thread::currentThread().getContextClassLoader());
	}

	fn get_u_r_ls(cl: &/* Java */ java::lang::ClassLoader /**/) -> &[/* Java */ java::net::URL /**/] {
		return if cl instanceof URLClassLoader { (cl as URLClassLoader).getURLs() } else { self.EMPTY_URL_ARRAY };
	}

	/// Converts the given class loader to a String calling {@link #toString(URLClassLoader)}.
	/// @param classLoader to URLClassLoader to convert.
	/// @return the formatted string.
	pub fn to_string(class_loader: &/* Java */ java::lang::ClassLoader /**/) -> String {
		if class_loader instanceof URLClassLoader {
			return org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils::to_string(class_loader as URLClassLoader);
		}
		return Objects::toString(class_loader);
	}

	/// Converts the given URLClassLoader to a String in the format {@code "URLClassLoader.toString() + [URL1, URL2, ...]"}.
	/// @param classLoader to URLClassLoader to convert.
	/// @return the formatted string.
	pub fn to_string(class_loader: &/* Java */ java::net::URLClassLoader /**/) -> String {
		return if class_loader != null { class_loader + Arrays::toString(&class_loader.getURLs()) } else { "null" };
	}

	pub fn new() -> org::apache::commons::lang3::class_loader_utils::ClassLoaderUtils {// empty
	}
}