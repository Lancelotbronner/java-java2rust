use java::util::Objects;

//@Immutable
pub struct ClassPathUtils;

impl ClassPathUtils {
	/// Converts a package name to a Java path ('/').
	/// @param path the source path.
	/// @return a package name.
	/// @throws NullPointerException if {@code path} is null.
	/// @since 3.13.0
	pub fn package_to_path(path: &java::lang::String) -> java::lang::String {
		return Objects::requireNonNull(path, "path").replace('.', '/');
	}

	/// Converts a Java path ('/') to a package name.
	/// @param path the source path.
	/// @return a package name.
	/// @throws NullPointerException if {@code path} is null.
	/// @since 3.13.0
	pub fn path_to_package(path: &java::lang::String) -> java::lang::String {
		return Objects::requireNonNull(path, "path").replace('/', '.');
	}

	/// Returns the fully qualified name for the resource with name {@code resourceName} relative to the given context.
	/// <p>
	/// Note that this method does not check whether the resource actually exists. It only constructs the name. Null inputs are not allowed.
	/// </p>
	/// <pre>
	/// ClassPathUtils.toFullyQualifiedName(StringUtils.class, "StringUtils.properties") = "org.apache.commons.lang3.StringUtils.properties"
	/// </pre>
	/// @param context      The context for constructing the name.
	/// @param resourceName the resource name to construct the fully qualified name for.
	/// @return the fully qualified name of the resource with name {@code resourceName}.
	/// @throws NullPointerException if either {@code context} or {@code resourceName} is null.
	pub fn to_fully_qualified_name(context: &java::lang::Class, resource_name: &java::lang::String) -> java::lang::String {
		Objects::requireNonNull(context, "context");
		Objects::requireNonNull(resource_name, "resourceName");
		return crate::org::apache::commons::lang3::class_path_utils::ClassPathUtils::to_fully_qualified_name(&context.getPackage(), resource_name);
	}

	/// Returns the fully qualified name for the resource with name {@code resourceName} relative to the given context.
	/// <p>
	/// Note that this method does not check whether the resource actually exists. It only constructs the name. Null inputs are not allowed.
	/// </p>
	/// <pre>
	/// ClassPathUtils.toFullyQualifiedName(StringUtils.class.getPackage(), "StringUtils.properties") = "org.apache.commons.lang3.StringUtils.properties"
	/// </pre>
	/// @param context      The context for constructing the name.
	/// @param resourceName the resource name to construct the fully qualified name for.
	/// @return the fully qualified name of the resource with name {@code resourceName}.
	/// @throws NullPointerException if either {@code context} or {@code resourceName} is null.
	pub fn to_fully_qualified_name(context: &java::lang::Package, resource_name: &java::lang::String) -> java::lang::String {
		Objects::requireNonNull(context, "context");
		Objects::requireNonNull(resource_name, "resourceName");
		return context.getName() + "." + resource_name;
	}

	/// Returns the fully qualified path for the resource with name {@code resourceName} relative to the given context.
	/// <p>
	/// Note that this method does not check whether the resource actually exists. It only constructs the path. Null inputs are not allowed.
	/// </p>
	/// <pre>
	/// ClassPathUtils.toFullyQualifiedPath(StringUtils.class, "StringUtils.properties") = "org/apache/commons/lang3/StringUtils.properties"
	/// </pre>
	/// @param context      The context for constructing the path.
	/// @param resourceName the resource name to construct the fully qualified path for.
	/// @return the fully qualified path of the resource with name {@code resourceName}.
	/// @throws NullPointerException if either {@code context} or {@code resourceName} is null.
	pub fn to_fully_qualified_path(context: &java::lang::Class, resource_name: &java::lang::String) -> java::lang::String {
		Objects::requireNonNull(context, "context");
		Objects::requireNonNull(resource_name, "resourceName");
		return crate::org::apache::commons::lang3::class_path_utils::ClassPathUtils::to_fully_qualified_path(&context.getPackage(), resource_name);
	}

	/// Returns the fully qualified path for the resource with name {@code resourceName} relative to the given context.
	/// <p>
	/// Note that this method does not check whether the resource actually exists. It only constructs the path. Null inputs are not allowed.
	/// </p>
	/// <pre>
	/// ClassPathUtils.toFullyQualifiedPath(StringUtils.class.getPackage(), "StringUtils.properties") = "org/apache/commons/lang3/StringUtils.properties"
	/// </pre>
	/// @param context      The context for constructing the path.
	/// @param resourceName the resource name to construct the fully qualified path for.
	/// @return the fully qualified path of the resource with name {@code resourceName}.
	/// @throws NullPointerException if either {@code context} or {@code resourceName} is null.
	pub fn to_fully_qualified_path(context: &java::lang::Package, resource_name: &java::lang::String) -> java::lang::String {
		Objects::requireNonNull(context, "context");
		Objects::requireNonNull(resource_name, "resourceName");
		return crate::org::apache::commons::lang3::class_path_utils::ClassPathUtils::package_to_path(&context.getName()) + "/" + resource_name;
	}

	pub fn new() -> crate::org::apache::commons::lang3::class_path_utils::ClassPathUtils {
		let mut self_ = ClassPathUtils;
	// empty
		self_
	}
}