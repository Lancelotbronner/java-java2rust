use java::io::File;
use java::nio::file::Path;
use java::nio::file::Paths;

/// Helpers for {@link System}.
/// <p>
/// If a system property cannot be read due to security restrictions, the corresponding field in this class will be set to {@code null} and a message will be
/// written to {@code System.err}.
/// </p>
/// <p>
/// #ThreadSafe#
/// </p>
/// @since 1.0
/// @see SystemProperties
pub struct SystemUtils;

impl SystemUtils {
	const OS_NAME_WINDOWS_PREFIX: java::lang::String = "Windows";

	pub const USER_HOME_KEY: java::lang::String = "user.home";

	pub const USER_NAME_KEY: java::lang::String = "user.name";

	pub const USER_DIR_KEY: java::lang::String = "user.dir";

	pub const JAVA_IO_TMPDIR_KEY: java::lang::String = "java.io.tmpdir";

	pub const JAVA_HOME_KEY: java::lang::String = "java.home";

	// System property constants
	// -----------------------------------------------------------------------
	// These MUST be declared first. Other constants depend on this.
	// Java version checks
	// -----------------------------------------------------------------------
	// These MUST be declared after those above as they depend on the
	// values being set up
	// Operating system checks
	// -----------------------------------------------------------------------
	// These MUST be declared after those above as they depend on the
	// values being set up
	// Please advise dev@commons.apache.org if you want another added
	// or a mistake corrected
	/// The constant {@code true} if this is z/OS.
	/// <p>
	/// The result depends on the value of the {@link #OS_NAME} constant.
	/// </p>
	/// <p>
	/// The field will return {@code false} if {@link #OS_NAME} is {@code null}.
	/// </p>
	/// <p>
	/// This value is initialized when the class is loaded.
	/// </p>
	/// @since 3.5
	// Values on a z/OS system I tested (Gary Gregory - 2016-03-12)
	// os.arch = s390x
	// os.encoding = ISO8859_1
	// os.name = z/OS
	/// Gets an environment variable, defaulting to {@code defaultValue} if the variable cannot be read.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code defaultValue} and a message is written to {@code System.err}.
	/// </p>
	/// @param name         the environment variable name.
	/// @param defaultValue the default value.
	/// @return the environment variable value or {@code defaultValue} if a security problem occurs.
	/// @since 3.8
	pub fn get_environment_variable(name: &java::lang::String, default_value: &java::lang::String) -> java::lang::String {
		let r0 = 'try0: {
			/* final */ let value: String = System::getenv(name);
			return if value == null { default_value } else { value };
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<SecurityException>(ex) => {
				// System.err.println("Caught a SecurityException reading the environment variable '" + name + "'.");
				return default_value;
			},
			Err(_) => {
				// System.err.println("Caught a SecurityException reading the environment variable '" + name + "'.");
				return default_value;
			},
			Ok(_) => {
				return if value == null { default_value } else { value };
			}
		}
	}

	/// Gets the host name from an environment variable ({@code COMPUTERNAME} on Windows, {@code HOSTNAME} elsewhere).
	/// <p>
	/// If you want to know what the network stack says is the host name, you should use {@code InetAddress.getLocalHost().getHostName()}.
	/// </p>
	/// @return the host name. Will be {@code null} if the environment variable is not defined.
	/// @since 3.6
	pub fn get_host_name() -> java::lang::String {
		return if crate::org::apache::commons::lang3::system_utils::IS_OS_WINDOWS { System::getenv("COMPUTERNAME") } else { System::getenv("HOSTNAME") };
	}

	/// Gets the current Java home directory as a {@link File}.
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getJavaHome()
	/// @since 2.1
	pub fn get_java_home() -> java::io::File {
		return File::new(&SystemProperties::get_java_home());
	}

	/// Gets the current Java home directory as a {@link File}.
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getJavaHome()
	/// @since 3.18.0
	pub fn get_java_home_path() -> java::nio::file::Path {
		return Paths::get(&SystemProperties::get_java_home());
	}

	/// Gets the current Java IO temporary directory as a {@link File}.
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getJavaIoTmpdir()
	/// @since 2.1
	pub fn get_java_io_tmp_dir() -> java::io::File {
		return File::new(&SystemProperties::get_java_io_tmpdir());
	}

	/// Gets the current Java IO temporary directory as a {@link Path}.
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getJavaIoTmpdir()
	/// @since 3.18.0
	pub fn get_java_io_tmp_dir_path() -> java::nio::file::Path {
		return Paths::get(&SystemProperties::get_java_io_tmpdir());
	}

	/// Tests if the Java version matches the version we are running.
	/// <p>
	/// The result depends on the value of the {@link #JAVA_SPECIFICATION_VERSION} constant.
	/// </p>
	/// @param versionPrefix the prefix for the Java version.
	/// @return true if matches, or false if not or can't determine.
	fn get_java_version_matches(version_prefix: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::system_utils::SystemUtils::is_java_version_match(crate::org::apache::commons::lang3::system_utils::JAVA_SPECIFICATION_VERSION, version_prefix);
	}

	/// Tests if the operating system matches the given name prefix and version prefix.
	/// <p>
	/// The result depends on the value of the {@link #OS_NAME} and {@link #OS_VERSION} constants.
	/// </p>
	/// <p>
	/// The method returns {@code false} if {@link #OS_NAME} or {@link #OS_VERSION} is {@code null}.
	/// </p>
	/// @param osNamePrefix    the prefix for the OS name.
	/// @param osVersionPrefix the prefix for the version.
	/// @return true if matches, or false if not or can't determine.
	fn get_os_matches(os_name_prefix: &java::lang::String, os_version_prefix: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::system_utils::SystemUtils::is_os_match(crate::org::apache::commons::lang3::system_utils::OS_NAME, crate::org::apache::commons::lang3::system_utils::OS_VERSION, os_name_prefix, os_version_prefix);
	}

	/// Tests if the operating system matches the given string with a case-insensitive comparison.
	/// <p>
	/// The result depends on the value of the {@link #OS_NAME} constant.
	/// </p>
	/// <p>
	/// The method returns {@code false} if {@link #OS_NAME} is {@code null}.
	/// </p>
	/// @param osNamePrefix the prefix for the OS name.
	/// @return true if matches, or false if not or can't determine.
	fn get_os_name_matches(os_name_prefix: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::system_utils::SystemUtils::is_os_name_match(crate::org::apache::commons::lang3::system_utils::OS_NAME, os_name_prefix);
	}

	/// Gets the current user directory as a {@link File}.
	/// <p>
	/// The result is based on the system property {@value SystemProperties#USER_DIR}.
	/// </p>
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getUserDir()
	/// @since 2.1
	pub fn get_user_dir() -> java::io::File {
		return File::new(&SystemProperties::get_user_dir());
	}

	/// Gets the current user directory as a {@link Path}.
	/// <p>
	/// The result is based on the system property {@value SystemProperties#USER_DIR}.
	/// </p>
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getUserDir()
	/// @since 3.18.0
	pub fn get_user_dir_path() -> java::nio::file::Path {
		return Paths::get(&SystemProperties::get_user_dir());
	}

	/// Gets the current user home directory as a {@link File}.
	/// <p>
	/// The result is based on the system property {@value SystemProperties#USER_HOME}.
	/// </p>
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getUserHome()
	/// @since 2.1
	pub fn get_user_home() -> java::io::File {
		return File::new(&SystemProperties::get_user_home());
	}

	/// Gets the current user home directory as a {@link Path}.
	/// <p>
	/// The result is based on the system property {@value SystemProperties#USER_HOME}.
	/// </p>
	/// @return a directory.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getUserHome()
	/// @since 3.18.0
	pub fn get_user_home_path() -> java::nio::file::Path {
		return Paths::get(&SystemProperties::get_user_home());
	}

	/// Gets the current user name.
	/// <p>
	/// The result is based on the system property {@value SystemProperties#USER_NAME}.
	/// </p>
	/// @return a name.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getUserName()
	/// @since 3.10
	/// @deprecated Use {@link SystemProperties#getUserName()}.
	pub fn get_user_name() -> java::lang::String {
		return SystemProperties::get_user_name();
	}

	/// Gets the user name.
	/// <p>
	/// The result is based on the system property {@value SystemProperties#USER_NAME}.
	/// </p>
	/// @param defaultValue A default value.
	/// @return a name.
	/// @throws SecurityException if a security manager exists and its {@code checkPropertyAccess} method doesn't allow access to the specified system property.
	/// @see SystemProperties#getUserName()
	/// @since 3.10
	/// @deprecated Use {@link SystemProperties#getUserName(String)}.
	pub fn get_user_name(default_value: &java::lang::String) -> java::lang::String {
		return SystemProperties::get_user_name(default_value);
	}

	/// Tests whether the {@link #JAVA_AWT_HEADLESS} value is {@code true}.
	/// <p>
	/// The result is based on the system property {@value SystemProperties#JAVA_AWT_HEADLESS}.
	/// </p>
	/// @return {@code true} if {@code JAVA_AWT_HEADLESS} is {@code "true"}, {@code false} otherwise.
	/// @see #JAVA_AWT_HEADLESS
	/// @since 2.1
	/// @since Java 1.4
	/// @deprecated Deprecated without replacement.
	pub fn is_java_awt_headless() -> bool {
		return Boolean::TRUE.toString().equals(crate::org::apache::commons::lang3::system_utils::JAVA_AWT_HEADLESS);
	}

	/// Tests whether the Java version is at least the requested version.
	/// <p>
	/// The result is based on the system property saved in {@link #JAVA_SPECIFICATION_VERSION}.
	/// </p>
	/// @param requiredVersion the required version, for example 1.31f.
	/// @return {@code true} if the actual version is equal or greater than the required version.
	pub fn is_java_version_at_least(required_version: &crate::org::apache::commons::lang3::java_version::JavaVersion) -> bool {
		return crate::org::apache::commons::lang3::system_utils::JAVA_SPECIFICATION_VERSION_AS_ENUM != null && crate::org::apache::commons::lang3::system_utils::JAVA_SPECIFICATION_VERSION_AS_ENUM.at_least(required_version);
	}

	/// Tests whether the Java version is at most the requested version.
	/// <p>
	/// The result is based on the system property saved in {@link #JAVA_SPECIFICATION_VERSION}.
	/// </p>
	/// @param requiredVersion the required version, for example 1.31f.
	/// @return {@code true} if the actual version is equal or less than the required version.
	/// @since 3.9
	pub fn is_java_version_at_most(required_version: &crate::org::apache::commons::lang3::java_version::JavaVersion) -> bool {
		return crate::org::apache::commons::lang3::system_utils::JAVA_SPECIFICATION_VERSION_AS_ENUM != null && crate::org::apache::commons::lang3::system_utils::JAVA_SPECIFICATION_VERSION_AS_ENUM.at_most(required_version);
	}

	/// Tests whether the Java version matches.
	/// <p>
	/// This method is package private instead of private to support unit test invocation.
	/// </p>
	/// @param version       the actual Java version.
	/// @param versionPrefix the prefix for the expected Java version.
	/// @return true if matches, or false if not or can't determine.
	fn is_java_version_match(version: &java::lang::String, version_prefix: &java::lang::String) -> bool {
		if version == null {
			return false;
		}
		return version.startsWith(version_prefix);
	}

	/// Tests whether the operating system matches.
	/// <p>
	/// This method is package private instead of private to support unit test invocation.
	/// </p>
	/// @param osName          the actual OS name.
	/// @param osVersion       the actual OS version.
	/// @param osNamePrefix    the prefix for the expected OS name.
	/// @param osVersionPrefix the prefix for the expected OS version.
	/// @return true if matches, or false if not or can't determine.
	fn is_os_match(os_name: &java::lang::String, os_version: &java::lang::String, os_name_prefix: &java::lang::String, os_version_prefix: &java::lang::String) -> bool {
		if os_name == null || os_version == null {
			return false;
		}
		return crate::org::apache::commons::lang3::system_utils::SystemUtils::is_os_name_match(os_name, os_name_prefix) && crate::org::apache::commons::lang3::system_utils::SystemUtils::is_os_version_match(os_version, os_version_prefix);
	}

	/// Tests whether the operating system matches with a case-insensitive comparison.
	/// <p>
	/// This method is package private instead of private to support unit test invocation.
	/// </p>
	/// @param osName       the actual OS name.
	/// @param osNamePrefix the prefix for the expected OS name.
	/// @return true for a case-insensitive match, or false if not.
	fn is_os_name_match(os_name: &java::lang::String, os_name_prefix: &java::lang::String) -> bool {
		if os_name == null {
			return false;
		}
		return crate::org::apache::commons::lang3::strings::CI.starts_with(os_name, os_name_prefix);
	}

	/// Tests whether the operating system version matches.
	/// <p>
	/// This method is package private instead of private to support unit test invocation.
	/// </p>
	/// @param osVersion       the actual OS version.
	/// @param osVersionPrefix the prefix for the expected OS version.
	/// @return true if matches, or false if not or can't determine.
	fn is_os_version_match(os_version: &java::lang::String, os_version_prefix: &java::lang::String) -> bool {
		if StringUtils::is_empty(os_version) {
			return false;
		}
		// Compare parts of the version string instead of using String.startsWith(String) because otherwise
		// osVersionPrefix 10.1 would also match osVersion 10.10
		/* final */ let version_prefix_parts: [String; _] = JavaVersion::split(os_version_prefix);
		/* final */ let version_parts: [String; _] = JavaVersion::split(os_version);
		for i in 0..Math::min(version_prefix_parts.length, version_parts.length) {
			if !version_prefix_parts[i].equals(version_parts[i]) {
				return false;
			}
		}
		return true;
	}

	pub fn new() -> crate::org::apache::commons::lang3::system_utils::SystemUtils {
		let mut self_ = SystemUtils;
		self_
	}
}

pub static FILE_ENCODING: java::lang::String = SystemProperties::get_file_encoding();

pub static FILE_SEPARATOR: java::lang::String = SystemProperties::get_file_separator();

pub static JAVA_AWT_FONTS: java::lang::String = SystemProperties::get_java_awt_fonts();

pub static JAVA_AWT_GRAPHICSENV: java::lang::String = SystemProperties::get_java_awt_graphicsenv();

pub static JAVA_AWT_HEADLESS: java::lang::String = SystemProperties::get_java_awt_headless();

pub static JAVA_AWT_PRINTERJOB: java::lang::String = SystemProperties::get_java_awt_printerjob();

pub static JAVA_CLASS_PATH: java::lang::String = SystemProperties::get_java_class_path();

pub static JAVA_CLASS_VERSION: java::lang::String = SystemProperties::get_java_class_version();

pub static JAVA_COMPILER: java::lang::String = SystemProperties::get_java_compiler();

pub static JAVA_ENDORSED_DIRS: java::lang::String = SystemProperties::get_java_endorsed_dirs();

pub static JAVA_EXT_DIRS: java::lang::String = SystemProperties::get_java_ext_dirs();

pub static JAVA_HOME: java::lang::String = SystemProperties::get_java_home();

pub static JAVA_IO_TMPDIR: java::lang::String = SystemProperties::get_java_io_tmpdir();

pub static JAVA_LIBRARY_PATH: java::lang::String = SystemProperties::get_java_library_path();

pub static JAVA_RUNTIME_NAME: java::lang::String = SystemProperties::get_java_runtime_name();

pub static JAVA_RUNTIME_VERSION: java::lang::String = SystemProperties::get_java_runtime_version();

pub static JAVA_SPECIFICATION_NAME: java::lang::String = SystemProperties::get_java_specification_name();

pub static JAVA_SPECIFICATION_VENDOR: java::lang::String = SystemProperties::get_java_specification_vendor();

pub static JAVA_SPECIFICATION_VERSION: java::lang::String = SystemProperties::get_java_specification_version();

static JAVA_SPECIFICATION_VERSION_AS_ENUM: crate::org::apache::commons::lang3::java_version::JavaVersion = JavaVersion::get(crate::org::apache::commons::lang3::system_utils::JAVA_SPECIFICATION_VERSION);

pub static JAVA_UTIL_PREFS_PREFERENCES_FACTORY: java::lang::String = SystemProperties::get_java_util_prefs_preferences_factory();

pub static JAVA_VENDOR: java::lang::String = SystemProperties::get_java_vendor();

pub static JAVA_VENDOR_URL: java::lang::String = SystemProperties::get_java_vendor_url();

pub static JAVA_VERSION: java::lang::String = SystemProperties::get_java_version();

pub static JAVA_VM_INFO: java::lang::String = SystemProperties::get_java_vm_info();

pub static JAVA_VM_NAME: java::lang::String = SystemProperties::get_java_vm_name();

pub static JAVA_VM_SPECIFICATION_NAME: java::lang::String = SystemProperties::get_java_vm_specification_name();

pub static JAVA_VM_SPECIFICATION_VENDOR: java::lang::String = SystemProperties::get_java_vm_specification_vendor();

pub static JAVA_VM_SPECIFICATION_VERSION: java::lang::String = SystemProperties::get_java_vm_specification_version();

pub static JAVA_VM_VENDOR: java::lang::String = SystemProperties::get_java_vm_vendor();

pub static JAVA_VM_VERSION: java::lang::String = SystemProperties::get_java_vm_version();

pub static LINE_SEPARATOR: java::lang::String = SystemProperties::get_line_separator();

pub static OS_ARCH: java::lang::String = SystemProperties::get_os_arch();

pub static OS_NAME: java::lang::String = SystemProperties::get_os_name();

pub static OS_VERSION: java::lang::String = SystemProperties::get_os_version();

pub static PATH_SEPARATOR: java::lang::String = SystemProperties::get_path_separator();

pub static USER_COUNTRY: java::lang::String = SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_COUNTRY, || SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_REGION));

pub static USER_DIR: java::lang::String = SystemProperties::get_user_dir();

pub static USER_HOME: java::lang::String = SystemProperties::get_user_home();

pub static USER_LANGUAGE: java::lang::String = SystemProperties::get_user_language();

pub static USER_NAME: java::lang::String = SystemProperties::get_user_name();

pub static USER_TIMEZONE: java::lang::String = SystemProperties::get_user_timezone();

pub static IS_JAVA_1_1: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.1");

pub static IS_JAVA_1_2: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.2");

pub static IS_JAVA_1_3: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.3");

pub static IS_JAVA_1_4: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.4");

pub static IS_JAVA_1_5: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.5");

pub static IS_JAVA_1_6: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.6");

pub static IS_JAVA_1_7: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.7");

pub static IS_JAVA_1_8: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("1.8");

pub static IS_JAVA_1_9: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("9");

pub static IS_JAVA_9: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("9");

pub static IS_JAVA_10: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("10");

pub static IS_JAVA_11: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("11");

pub static IS_JAVA_12: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("12");

pub static IS_JAVA_13: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("13");

pub static IS_JAVA_14: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("14");

pub static IS_JAVA_15: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("15");

pub static IS_JAVA_16: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("16");

pub static IS_JAVA_17: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("17");

pub static IS_JAVA_18: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("18");

pub static IS_JAVA_19: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("19");

pub static IS_JAVA_20: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("20");

pub static IS_JAVA_21: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("21");

pub static IS_JAVA_22: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("22");

pub static IS_JAVA_23: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("23");

pub static IS_JAVA_24: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("24");

pub static IS_JAVA_25: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("25");

pub static IS_JAVA_26: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_java_version_matches("26");

pub static IS_OS_AIX: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("AIX");

pub static IS_OS_ANDROID: bool = crate::org::apache::commons::lang3::strings::CS.contains(&SystemProperties::get_java_vendor(), "Android");

pub static IS_OS_HP_UX: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("HP-UX");

pub static IS_OS_400: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("OS/400");

pub static IS_OS_IRIX: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("Irix");

pub static IS_OS_LINUX: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("Linux");

pub static IS_OS_MAC: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("Mac");

pub static IS_OS_MAC_OSX: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("Mac OS X");

pub static IS_OS_MAC_OSX_CHEETAH: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.0");

pub static IS_OS_MAC_OSX_PUMA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.1");

pub static IS_OS_MAC_OSX_JAGUAR: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.2");

pub static IS_OS_MAC_OSX_PANTHER: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.3");

pub static IS_OS_MAC_OSX_TIGER: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.4");

pub static IS_OS_MAC_OSX_LEOPARD: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.5");

pub static IS_OS_MAC_OSX_SNOW_LEOPARD: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.6");

pub static IS_OS_MAC_OSX_LION: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.7");

pub static IS_OS_MAC_OSX_MOUNTAIN_LION: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.8");

pub static IS_OS_MAC_OSX_MAVERICKS: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.9");

pub static IS_OS_MAC_OSX_YOSEMITE: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.10");

pub static IS_OS_MAC_OSX_EL_CAPITAN: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.11");

pub static IS_OS_MAC_OSX_SIERRA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.12");

pub static IS_OS_MAC_OSX_HIGH_SIERRA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.13");

pub static IS_OS_MAC_OSX_MOJAVE: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.14");

pub static IS_OS_MAC_OSX_CATALINA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "10.15");

pub static IS_OS_MAC_OSX_BIG_SUR: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "11");

pub static IS_OS_MAC_OSX_MONTEREY: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "12");

pub static IS_OS_MAC_OSX_VENTURA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "13");

pub static IS_OS_MAC_OSX_SONOMA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "14");

pub static IS_OS_MAC_OSX_SEQUOIA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_matches("Mac OS X", "15");

pub static IS_OS_FREE_BSD: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("FreeBSD");

pub static IS_OS_OPEN_BSD: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("OpenBSD");

pub static IS_OS_NET_BSD: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("NetBSD");

pub static IS_OS_NETWARE: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("Netware");

pub static IS_OS_OS2: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("OS/2");

pub static IS_OS_SOLARIS: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("Solaris");

pub static IS_OS_SUN_OS: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("SunOS");

pub static IS_OS_UNIX: bool = crate::org::apache::commons::lang3::system_utils::IS_OS_AIX || crate::org::apache::commons::lang3::system_utils::IS_OS_HP_UX || crate::org::apache::commons::lang3::system_utils::IS_OS_IRIX || crate::org::apache::commons::lang3::system_utils::IS_OS_LINUX || crate::org::apache::commons::lang3::system_utils::IS_OS_MAC_OSX || crate::org::apache::commons::lang3::system_utils::IS_OS_SOLARIS || crate::org::apache::commons::lang3::system_utils::IS_OS_SUN_OS || crate::org::apache::commons::lang3::system_utils::IS_OS_FREE_BSD || crate::org::apache::commons::lang3::system_utils::IS_OS_OPEN_BSD || crate::org::apache::commons::lang3::system_utils::IS_OS_NET_BSD;

pub static IS_OS_WINDOWS: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX);

pub static IS_OS_WINDOWS_2000: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 2000");

pub static IS_OS_WINDOWS_2003: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 2003");

pub static IS_OS_WINDOWS_2008: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " Server 2008");

pub static IS_OS_WINDOWS_2012: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " Server 2012");

pub static IS_OS_WINDOWS_95: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 95");

pub static IS_OS_WINDOWS_98: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 98");

pub static IS_OS_WINDOWS_ME: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " Me");

pub static IS_OS_WINDOWS_NT: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " NT");

pub static IS_OS_WINDOWS_XP: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " XP");

pub static IS_OS_WINDOWS_VISTA: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " Vista");

pub static IS_OS_WINDOWS_7: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 7");

pub static IS_OS_WINDOWS_8: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 8");

pub static IS_OS_WINDOWS_10: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 10");

pub static IS_OS_WINDOWS_11: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches(crate::org::apache::commons::lang3::system_utils::SystemUtils::OS_NAME_WINDOWS_PREFIX + " 11");

pub static IS_OS_ZOS: bool = crate::org::apache::commons::lang3::system_utils::SystemUtils::get_os_name_matches("z/OS");

pub static AWT_TOOLKIT: java::lang::String = SystemProperties::get_awt_toolkit();