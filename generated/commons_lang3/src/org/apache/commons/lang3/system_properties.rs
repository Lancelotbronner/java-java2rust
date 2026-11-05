use java::nio::file::Path;
use java::nio::file::Paths;
use java::util::function::BooleanSupplier;
use java::util::function::IntSupplier;
use java::util::function::LongSupplier;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::function::suppliers::Suppliers;

/// Accesses current <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Property</a> names and values.
/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
/// @since 3.13.0
pub struct SystemProperties;

impl SystemProperties {
	pub const APPLE_AWT_ENABLE_TEMPLATE_IMAGES: java::lang::String = "apple.awt.enableTemplateImages";

	pub const AWT_TOOLKIT: java::lang::String = "awt.toolkit";

	pub const COM_SUN_JNDI_LDAP_OBJECT_TRUST_SERIAL_DATA: java::lang::String = "com.sun.jndi.ldap.object.trustSerialData";

	pub const COM_SUN_NET_HTTP_SERVER_HTTP_SERVER_PROVIDER: java::lang::String = "com.sun.net.httpserver.HttpServerProvider";

	pub const FILE_ENCODING: java::lang::String = "file.encoding";

	pub const FILE_SEPARATOR: java::lang::String = "file.separator";

	pub const FTP_NON_PROXY_HOST: java::lang::String = "ftp.nonProxyHosts";

	pub const FTP_PROXY_HOST: java::lang::String = "ftp.proxyHost";

	pub const FTP_PROXY_PORT: java::lang::String = "ftp.proxyPort";

	pub const HTTP_AGENT: java::lang::String = "http.agent";

	pub const HTTP_AUTH_DIGEST_CNONCE_REPEAT: java::lang::String = "http.auth.digest.cnonceRepeat";

	pub const HTTP_AUTH_DIGEST_RE_ENABLED_ALGORITHMS: java::lang::String = "http.auth.digest.reEnabledAlgorithms";

	pub const HTTP_AUTH_DIGEST_VALIDATE_PROXY: java::lang::String = "http.auth.digest.validateProxy";

	pub const HTTP_AUTH_DIGEST_VALIDATE_SERVER: java::lang::String = "http.auth.digest.validateServer";

	pub const HTTP_AUTH_NTLM_DOMAIN: java::lang::String = "http.auth.ntlm.domain";

	pub const HTTP_KEEP_ALIVE: java::lang::String = "http.keepAlive";

	pub const HTTP_KEEP_ALIVE_TIME_PROXY: java::lang::String = "http.keepAlive.time.proxy";

	pub const HTTP_KEEP_ALIVE_TIME_SERVER: java::lang::String = "http.keepAlive.time.server";

	pub const HTTP_MAX_CONNECTIONS: java::lang::String = "http.maxConnections";

	pub const HTTP_MAX_REDIRECTS: java::lang::String = "http.maxRedirects";

	pub const HTTP_NON_PROXY_HOSTS: java::lang::String = "http.nonProxyHosts";

	pub const HTTP_PROXY_HOST: java::lang::String = "http.proxyHost";

	pub const HTTP_PROXY_PORT: java::lang::String = "http.proxyPort";

	pub const HTTPS_PROXY_HOST: java::lang::String = "https.proxyHost";

	pub const HTTPS_PROXY_PORT: java::lang::String = "https.proxyPort";

	pub const JAVA_AWT_FONTS: java::lang::String = "java.awt.fonts";

	pub const JAVA_AWT_GRAPHICSENV: java::lang::String = "java.awt.graphicsenv";

	pub const JAVA_AWT_HEADLESS: java::lang::String = "java.awt.headless";

	pub const JAVA_AWT_PRINTERJOB: java::lang::String = "java.awt.printerjob";

	pub const JAVA_CLASS_PATH: java::lang::String = "java.class.path";

	pub const JAVA_CLASS_VERSION: java::lang::String = "java.class.version";

	pub const JAVA_COMPILER: java::lang::String = "java.compiler";

	pub const JAVA_CONTENT_HANDLER_PKGS: java::lang::String = "java.content.handler.pkgs";

	pub const JAVA_ENDORSED_DIRS: java::lang::String = "java.endorsed.dirs";

	pub const JAVA_EXT_DIRS: java::lang::String = "java.ext.dirs";

	pub const JAVA_HOME: java::lang::String = "java.home";

	pub const JAVA_IO_TMPDIR: java::lang::String = "java.io.tmpdir";

	pub const JAVA_LIBRARY_PATH: java::lang::String = "java.library.path";

	pub const JAVA_LOCALE_PROVIDERS: java::lang::String = "java.locale.providers";

	pub const JAVA_LOCALE_USE_OLD_ISO_CODES: java::lang::String = "java.locale.useOldISOCodes";

	pub const JAVA_NET_PREFER_IPV4_STACK: java::lang::String = "java.net.preferIPv4Stack";

	pub const JAVA_NET_PREFER_IPV6_ADDRESSES: java::lang::String = "java.net.preferIPv6Addresses";

	pub const JAVA_NET_SOCKS_PASSWORD: java::lang::String = "java.net.socks.password";

	pub const JAVA_NET_SOCKS_USER_NAME: java::lang::String = "java.net.socks.username";

	pub const JAVA_NET_USE_SYSTEM_PROXIES: java::lang::String = "java.net.useSystemProxies";

	pub const JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_INITIAL_SIZE: java::lang::String = "java.nio.channels.DefaultThreadPool.initialSize";

	pub const JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_THREAD_FACTORY: java::lang::String = "java.nio.channels.DefaultThreadPool.threadFactory";

	pub const JAVA_NIO_CHANNELS_SPI_ASYNCHRONOUS_CHANNEL_PROVIDER: java::lang::String = "java.nio.channels.spi.AsynchronousChannelProvider";

	pub const JAVA_NIO_CHANNELS_SPI_SELECTOR_PROVIDER: java::lang::String = "java.nio.channels.spi.SelectorProvider";

	pub const JAVA_NIO_FILE_SPI_DEFAULT_FILE_SYSTEM_PROVIDER: java::lang::String = "java.nio.file.spi.DefaultFileSystemProvider";

	pub const JAVA_PROPERTIES_DATE: java::lang::String = "java.properties.date";

	pub const JAVA_PROTOCOL_HANDLER_PKGS: java::lang::String = "java.protocol.handler.pkgs";

	pub const JAVA_RMI_SERVER_CODEBASE: java::lang::String = "java.rmi.server.codebase";

	pub const JAVA_RMI_SERVER_HOST_NAME: java::lang::String = "java.rmi.server.hostname";

	pub const JAVA_RMI_SERVER_RANDOM_IDS: java::lang::String = "java.rmi.server.randomIDs";

	pub const JAVA_RMI_SERVER_RMI_CLASS_LOADER_SPI: java::lang::String = "java.rmi.server.RMIClassLoaderSpi";

	pub const JAVA_RUNTIME_NAME: java::lang::String = "java.runtime.name";

	pub const JAVA_RUNTIME_VERSION: java::lang::String = "java.runtime.version";

	pub const JAVA_SECURITY_AUTH_LOGIN_CONFIG: java::lang::String = "java.security.auth.login.config";

	pub const JAVA_SECURITY_KERBEROS_CONF: java::lang::String = "java.security.krb5.conf";

	pub const JAVA_SECURITY_KERBEROS_KDC: java::lang::String = "java.security.krb5.kdc";

	pub const JAVA_SECURITY_KERBEROS_REALM: java::lang::String = "java.security.krb5.realm";

	pub const JAVA_SECURITY_DEBUG: java::lang::String = "java.security.debug";

	pub const JAVA_SECURITY_MANAGER: java::lang::String = "java.security.manager";

	pub const JAVA_SPECIFICATION_MAINTENANCE_VERSION: java::lang::String = "java.specification.maintenance.version";

	pub const JAVA_SPECIFICATION_NAME: java::lang::String = "java.specification.name";

	pub const JAVA_SPECIFICATION_VENDOR: java::lang::String = "java.specification.vendor";

	pub const JAVA_SPECIFICATION_VERSION: java::lang::String = "java.specification.version";

	pub const JAVA_SYSTEM_CLASS_LOADER: java::lang::String = "java.system.class.loader";

	pub const JAVA_TIME_ZONE_DEFAULT_ZONE_RULES_PROVIDER: java::lang::String = "java.time.zone.DefaultZoneRulesProvider";

	pub const JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_EXCEPTION_HANDLER: java::lang::String = "java.util.concurrent.ForkJoinPool.common.exceptionHandler";

	pub const JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_MAXIMUM_SPARES: java::lang::String = "java.util.concurrent.ForkJoinPool.common.maximumSpares";

	pub const JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_PARALLELISM: java::lang::String = "java.util.concurrent.ForkJoinPool.common.parallelism";

	pub const JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_THREAD_FACTORY: java::lang::String = "java.util.concurrent.ForkJoinPool.common.threadFactory";

	pub const JAVA_UTIL_CURRENCY_DATA: java::lang::String = "java.util.currency.data";

	pub const JAVA_UTIL_LOGGING_CONFIG_CLASS: java::lang::String = "java.util.logging.config.class";

	pub const JAVA_UTIL_LOGGING_CONFIG_FILE: java::lang::String = "java.util.logging.config.file";

	pub const JAVA_UTIL_LOGGING_SIMPLE_FORMATTER_FORMAT: java::lang::String = "java.util.logging.simpleformatter.format";

	pub const JAVA_UTIL_PREFS_PREFERENCES_FACTORY: java::lang::String = "java.util.prefs.PreferencesFactory";

	pub const JAVA_UTIL_PROPERTY_RESOURCE_BUNDLE_ENCODING: java::lang::String = "java.util.PropertyResourceBundle.encoding";

	pub const JAVA_VENDOR: java::lang::String = "java.vendor";

	pub const JAVA_VENDOR_URL: java::lang::String = "java.vendor.url";

	pub const JAVA_VENDOR_VERSION: java::lang::String = "java.vendor.version";

	pub const JAVA_VERSION: java::lang::String = "java.version";

	pub const JAVA_VERSION_DATE: java::lang::String = "java.version.date";

	pub const JAVA_VM_INFO: java::lang::String = "java.vm.info";

	pub const JAVA_VM_NAME: java::lang::String = "java.vm.name";

	pub const JAVA_VM_SPECIFICATION_NAME: java::lang::String = "java.vm.specification.name";

	pub const JAVA_VM_SPECIFICATION_VENDOR: java::lang::String = "java.vm.specification.vendor";

	pub const JAVA_VM_SPECIFICATION_VERSION: java::lang::String = "java.vm.specification.version";

	pub const JAVA_VM_VENDOR: java::lang::String = "java.vm.vendor";

	pub const JAVA_VM_VERSION: java::lang::String = "java.vm.version";

	pub const JAVA_XML_CONFIG_FILE: java::lang::String = "java.xml.config.file";

	pub const JAVAX_ACCESSIBILITY_ASSISTIVE_TECHNOLOGIES: java::lang::String = "javax.accessibility.assistive_technologies";

	pub const JAVAX_NET_SSL_SESSION_CACHE_SIZE: java::lang::String = "javax.net.ssl.sessionCacheSize";

	pub const JAVAX_RMI_SSL_CLIENT_ENABLED_CIPHER_SUITES: java::lang::String = "javax.rmi.ssl.client.enabledCipherSuites";

	pub const JAVAX_RMI_SSL_CLIENT_ENABLED_PROTOCOLS: java::lang::String = "javax.rmi.ssl.client.enabledProtocols";

	pub const JAVAX_SECURITY_AUTH_USE_SUBJECT_CREDS_ONLY: java::lang::String = "javax.security.auth.useSubjectCredsOnly";

	pub const JAVAX_SMART_CARD_IO_TERMINAL_FACTORY_DEFAULT_TYPE: java::lang::String = "javax.smartcardio.TerminalFactory.DefaultType";

	pub const JDBC_DRIVERS: java::lang::String = "jdbc.drivers";

	pub const JDK_HTTP_AUTH_PROXYING_DISABLED_SCHEMES: java::lang::String = "jdk.http.auth.proxying.disabledSchemes";

	pub const JDK_HTTP_AUTH_TUNNELING_DISABLED_SCHEMES: java::lang::String = "jdk.http.auth.tunneling.disabledSchemes";

	pub const JDK_HTTP_CLIENT_ALLOW_RESTRICTED_HEADERS: java::lang::String = "jdk.httpclient.allowRestrictedHeaders";

	pub const JDK_HTTP_CLIENT_AUTH_RETRY_LIMIT: java::lang::String = "jdk.httpclient.auth.retrylimit";

	pub const JDK_HTTP_CLIENT_BUF_SIZE: java::lang::String = "jdk.httpclient.bufsize";

	pub const JDK_HTTP_CLIENT_CONNECTION_POOL_SIZE: java::lang::String = "jdk.httpclient.connectionPoolSize";

	pub const JDK_HTTP_CLIENT_CONNECTION_WINDOW_SIZE: java::lang::String = "jdk.httpclient.connectionWindowSize";

	pub const JDK_HTTP_CLIENT_DISABLE_RETRY_CONNECT: java::lang::String = "jdk.httpclient.disableRetryConnect";

	pub const JDK_HTTP_CLIENT_ENABLE_ALL_METHOD_RETRY: java::lang::String = "jdk.httpclient.enableAllMethodRetry";

	pub const JDK_HTTP_CLIENT_ENABLE_PUSH: java::lang::String = "jdk.httpclient.enablepush";

	pub const JDK_HTTP_CLIENT_HPACK_MAX_HEADER_TABLE_SIZE: java::lang::String = "jdk.httpclient.hpack.maxheadertablesize";

	pub const JDK_HTTP_CLIENT_HTTP_CLIENT_LOG: java::lang::String = "jdk.httpclient.HttpClient.log";

	pub const JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT: java::lang::String = "jdk.httpclient.keepalive.timeout";

	pub const JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT_H2: java::lang::String = "jdk.httpclient.keepalive.timeout.h2";

	pub const JDK_HTTP_CLIENT_MAX_FRAME_SIZE: java::lang::String = "jdk.httpclient.maxframesize";

	pub const JDK_HTTP_CLIENT_MAX_STREAMS: java::lang::String = "jdk.httpclient.maxstreams";

	pub const JDK_HTTP_CLIENT_RECEIVE_BUFFER_SIZE: java::lang::String = "jdk.httpclient.receiveBufferSize";

	pub const JDK_HTTP_CLIENT_REDIRECTS_RETRY_LIMIT: java::lang::String = "jdk.httpclient.redirects.retrylimit";

	pub const JDK_HTTP_CLIENT_SEND_BUFFER_SIZE: java::lang::String = "jdk.httpclient.sendBufferSize";

	pub const JDK_HTTP_CLIENT_WEB_SOCKET_WRITE_BUFFER_SIZE: java::lang::String = "jdk.httpclient.websocket.writeBufferSize";

	pub const JDK_HTTP_CLIENT_WINDOW_SIZE: java::lang::String = "jdk.httpclient.windowsize";

	pub const JDK_HTTP_SERVER_MAX_CONNECTIONS: java::lang::String = "jdk.httpserver.maxConnections";

	pub const JDK_HTTPS_NEGOTIATE_CBT: java::lang::String = "jdk.https.negotiate.cbt";

	pub const JDK_INCLUDE_IN_EXCEPTIONS: java::lang::String = "jdk.includeInExceptions";

	pub const JDK_INTERNAL_HTTP_CLIENT_DISABLE_HOST_NAME_VERIFICATION: java::lang::String = "jdk.internal.httpclient.disableHostnameVerification";

	pub const JDK_IO_PERMISSIONS_USE_CANONICAL_PATH: java::lang::String = "jdk.io.permissionsUseCanonicalPath";

	pub const JDK_JNDI_LDAP_OBJECT_FACTORIES_FILTER: java::lang::String = "jdk.jndi.ldap.object.factoriesFilter";

	pub const JDK_JNDI_OBJECT_FACTORIES_FILTER: java::lang::String = "jdk.jndi.object.factoriesFilter";

	pub const JDK_JNDI_RMI_OBJECT_FACTORIES_FILTER: java::lang::String = "jdk.jndi.rmi.object.factoriesFilter";

	pub const JDK_MODULE_MAIN: java::lang::String = "jdk.module.main";

	pub const JDK_MODULE_MAIN_CLASS: java::lang::String = "jdk.module.main.class";

	pub const JDK_MODULE_PATH: java::lang::String = "jdk.module.path";

	pub const JDK_MODULE_UPGRADE_PATH: java::lang::String = "jdk.module.upgrade.path";

	pub const JDK_NET_UNIX_DOMAIN_TMPDIR: java::lang::String = "jdk.net.unixdomain.tmpdir";

	pub const JDK_NET_URL_CLASS_PATH_SHOW_IGNORED_CLASS_PATH_ENTRIES: java::lang::String = "jdk.net.URLClassPath.showIgnoredClassPathEntries";

	pub const JDK_SERIAL_FILTER: java::lang::String = "jdk.serialFilter";

	pub const JDK_SERIAL_FILTER_FACTORY: java::lang::String = "jdk.serialFilterFactory";

	pub const JDK_TLS_CLIENT_SIGNATURE_SCHEMES: java::lang::String = "jdk.tls.client.SignatureSchemes";

	pub const JDK_TLS_NAMED_GROUPS: java::lang::String = "jdk.tls.namedGroups";

	pub const JDK_TLS_SERVER_SIGNATURE_SCHEMES: java::lang::String = "jdk.tls.server.SignatureSchemes";

	pub const JDK_VIRTUAL_THREAD_SCHEDULER_MAXPOOLSIZE: java::lang::String = "jdk.virtualThreadScheduler.maxPoolSize";

	pub const JDK_VIRTUAL_THREAD_SCHEDULER_PARALLELISM: java::lang::String = "jdk.virtualThreadScheduler.parallelism";

	pub const JDK_XML_CDATA_CHUNK_SIZE: java::lang::String = "jdk.xml.cdataChunkSize";

	pub const JDK_XML_DTD_SUPPORT: java::lang::String = "jdk.xml.dtd.support";

	pub const JDK_XML_ELEMENT_ATTRIBUTE_LIMIT: java::lang::String = "jdk.xml.elementAttributeLimit";

	pub const JDK_XML_ENABLE_EXTENSION_FUNCTIONS: java::lang::String = "jdk.xml.enableExtensionFunctions";

	pub const JDK_XML_ENTITY_EXPANSION_LIMIT: java::lang::String = "jdk.xml.entityExpansionLimit";

	pub const JDK_XML_ENTITY_REPLACEMENT_LIMIT: java::lang::String = "jdk.xml.entityReplacementLimi_t";

	pub const JDK_XML_IS_STANDALONE: java::lang::String = "jdk.xml.isStandalone";

	pub const JDK_XML_JDK_CATALOG_RESOLVE: java::lang::String = "jdk.xml.jdkcatalog.resolve";

	pub const JDK_XML_MAX_ELEMENT_DEPTH: java::lang::String = "jdk.xml.maxElementDepth";

	pub const JDK_XML_MAX_GENERAL_ENTITY_SIZE_LIMIT: java::lang::String = "jdk.xml.maxGeneralEntitySizeLimit";

	pub const JDK_XML_MAX_OCCUR_LIMIT: java::lang::String = "jdk.xml.maxOccurLimit";

	pub const JDK_XML_MAX_PARAMETER_ENTITY_SIZE_LIMIT: java::lang::String = "jdk.xml.maxParameterEntitySizeLimit";

	pub const JDK_XML_MAX_XML_NAME_LIMIT: java::lang::String = "jdk.xml.maxXMLNameLimit";

	pub const JDK_XML_OVERRIDE_DEFAULT_PARSER: java::lang::String = "jdk.xml.overrideDefaultParser";

	pub const JDK_XML_RESET_SYMBOL_TABLE: java::lang::String = "jdk.xml.resetSymbolTable";

	pub const JDK_XML_TOTAL_ENTITY_SIZE_LIMIT: java::lang::String = "jdk.xml.totalEntitySizeLimit";

	pub const JDK_XML_XSLTC_IS_STANDALONE: java::lang::String = "jdk.xml.xsltcIsStandalone";

	pub const LINE_SEPARATOR: java::lang::String = "line.separator";

	pub const NATIVE_ENCODING: java::lang::String = "native.encoding";

	pub const NETWORK_ADDRESS_CACHE_NEGATIVE_TTL: java::lang::String = "networkaddress.cache.negative.ttl";

	pub const NETWORK_ADDRESS_CACHE_STALE_TTL: java::lang::String = "networkaddress.cache.stale.ttl";

	pub const NETWORK_ADDRESS_CACHE_TTL: java::lang::String = "networkaddress.cache.ttl";

	pub const ORG_JCP_XML_DSIG_SECURE_VALIDATION: java::lang::String = "org.jcp.xml.dsig.securevalidation";

	pub const ORG_OPENJDK_JAVA_UTIL_STREAM_TRIPWIRE: java::lang::String = "org.openjdk.java.util.stream.tripwire";

	pub const OS_ARCH: java::lang::String = "os.arch";

	pub const OS_NAME: java::lang::String = "os.name";

	pub const OS_VERSION: java::lang::String = "os.version";

	pub const PATH_SEPARATOR: java::lang::String = "path.separator";

	pub const SOCKS_PROXY_HOST: java::lang::String = "socksProxyHost";

	pub const SOCKS_PROXY_PORT: java::lang::String = "socksProxyPort";

	pub const SOCKS_PROXY_VERSION: java::lang::String = "socksProxyVersion";

	pub const STDERR_ENCODING: java::lang::String = "stderr.encoding";

	pub const STDOUT_ENCODING: java::lang::String = "stdout.encoding";

	pub const SUN_NET_HTTP_SERVER_DRAIN_AMOUNT: java::lang::String = "sun.net.httpserver.drainAmount";

	pub const SUN_NET_HTTP_SERVER_IDLE_INTERVAL: java::lang::String = "sun.net.httpserver.idleInterval";

	pub const SUN_NET_HTTP_SERVER_MAX_IDLE_CONNECTIONS: java::lang::String = "sun.net.httpserver.maxIdleConnections";

	pub const SUN_NET_HTTP_SERVER_MAX_REQ_HEADERS: java::lang::String = "sun.net.httpserver.maxReqHeaders";

	pub const SUN_NET_HTTP_SERVER_MAX_REQ_TIME: java::lang::String = "sun.net.httpserver.maxReqTime";

	pub const SUN_NET_HTTP_SERVER_MAX_RSP_TIME: java::lang::String = "sun.net.httpserver.maxRspTime";

	pub const SUN_NET_HTTP_SERVER_NO_DELAY: java::lang::String = "sun.net.httpserver.nodelay";

	pub const SUN_SECURITY_KRB5_PRINCIPAL: java::lang::String = "sun.security.krb5.principal";

	pub const USER_COUNTRY: java::lang::String = "user.country";

	pub const USER_DIR: java::lang::String = "user.dir";

	pub const USER_EXTENSIONS: java::lang::String = "user.extensions";

	pub const USER_HOME: java::lang::String = "user.home";

	pub const USER_LANGUAGE: java::lang::String = "user.language";

	pub const USER_NAME: java::lang::String = "user.name";

	pub const USER_REGION: java::lang::String = "user.region";

	pub const USER_SCRIPT: java::lang::String = "user.script";

	pub const USER_TIMEZONE: java::lang::String = "user.timezone";

	pub const USER_VARIANT: java::lang::String = "user.variant";

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_apple_awt_enable_template_images() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::APPLE_AWT_ENABLE_TEMPLATE_IMAGES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #AWT_TOOLKIT
	/// @deprecated Deprecated without replacement.
	pub fn get_awt_toolkit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::AWT_TOOLKIT);
	}

	/// Gets the current value for the property named {@code "SimpleClassName.Key"} as a {@code boolean}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param clazz           The Class to use for the SimpleClassName.
	/// @param key             The subkey.
	/// @param defaultIfAbsent The default value.
	/// @return an int or {@code defaultIfAbsent}'s value.
	/// @see Class#getSimpleName()
	/// @since 3.19.0
	pub fn get_boolean(clazz: &java::lang::Class, key: &java::lang::String, default_if_absent: &java::util::function::BooleanSupplier) -> bool {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_boolean(&crate::org::apache::commons::lang3::system_properties::SystemProperties::to_key(clazz, key, true), default_if_absent);
	}

	/// Gets the current value for the property named {@code key} as a {@code boolean}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return a {@code boolean} or {@code defaultIfAbsent}'s value.
	pub fn get_boolean(key: &java::lang::String, default_if_absent: &java::util::function::BooleanSupplier) -> bool {
		/* final */ let str: String = crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
		return if str == null { default_if_absent != null && default_if_absent.getAsBoolean() } else { Boolean::parseBoolean(str) };
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_com_sun_jndi_ldap_object_trust_serial_data() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::COM_SUN_JNDI_LDAP_OBJECT_TRUST_SERIAL_DATA);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_com_sun_net_http_server_http_server_provider() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::COM_SUN_NET_HTTP_SERVER_HTTP_SERVER_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_file_encoding() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::FILE_ENCODING);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_file_separator() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::FILE_SEPARATOR);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_ftp_non_proxy_host() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::FTP_NON_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_ftp_proxy_host() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::FTP_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_ftp_proxy_port() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::FTP_PROXY_PORT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_agent() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_AGENT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_cnonce_repeat() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_AUTH_DIGEST_CNONCE_REPEAT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_reenabled_algorithms() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_AUTH_DIGEST_RE_ENABLED_ALGORITHMS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_validate_proxy() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_AUTH_DIGEST_VALIDATE_PROXY);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_validate_server() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_AUTH_DIGEST_VALIDATE_SERVER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_ntlm_domain() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_AUTH_NTLM_DOMAIN);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_keep_alive() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_KEEP_ALIVE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_keep_alive_time_proxy() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_KEEP_ALIVE_TIME_PROXY);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_keep_alive_time_server() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_KEEP_ALIVE_TIME_SERVER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_max_connections() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_MAX_CONNECTIONS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_max_redirects() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_MAX_REDIRECTS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_non_proxy_hosts() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_NON_PROXY_HOSTS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_proxy_host() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_proxy_port() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTP_PROXY_PORT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_https_proxy_host() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTPS_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_https_proxy_port() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::HTTPS_PROXY_PORT);
	}

	/// Gets the current value for the property named {@code "SimpleClassName.Key"} as an {@code int}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param clazz           The Class to use for the SimpleClassName.
	/// @param key             The subkey.
	/// @param defaultIfAbsent The default value.
	/// @return an int or {@code defaultIfAbsent}'s value.
	/// @see Class#getSimpleName()
	/// @since 3.19.0
	pub fn get_int(clazz: &java::lang::Class, key: &java::lang::String, default_if_absent: &java::util::function::IntSupplier) -> i32 {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_int(&crate::org::apache::commons::lang3::system_properties::SystemProperties::to_key(clazz, key, true), default_if_absent);
	}

	/// Gets the current value for the property named {@code key} as an {@code int}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return an {@code int} or {@code defaultIfAbsent}'s value.
	pub fn get_int(key: &java::lang::String, default_if_absent: &java::util::function::IntSupplier) -> i32 {
		/* final */ let str: String = crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
		return if str == null { if default_if_absent != null { default_if_absent.getAsInt() } else { 0 } } else { Integer::parseInt(str) };
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #JAVA_AWT_FONTS
	/// @deprecated Deprecated without replacement.
	pub fn get_java_awt_fonts() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_AWT_FONTS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @deprecated Deprecated without replacement.
	pub fn get_java_awt_graphicsenv() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_AWT_GRAPHICSENV);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #JAVA_AWT_HEADLESS
	/// @deprecated Deprecated without replacement.
	pub fn get_java_awt_headless() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_AWT_HEADLESS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #JAVA_AWT_PRINTERJOB
	/// @deprecated Deprecated without replacement.
	pub fn get_java_awt_printerjob() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_AWT_PRINTERJOB);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">java.class.path</a>
	/// @see #JAVA_CLASS_PATH
	pub fn get_java_class_path() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_CLASS_PATH);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_class_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_CLASS_VERSION);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://bugs.openjdk.org/browse/JDK-8305998">JDK-8305998</a>
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @deprecated Deprecated without replacement.
	pub fn get_java_compiler() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_COMPILER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_content_handler_pkgs() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_CONTENT_HANDLER_PKGS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @deprecated Deprecated without replacement.
	pub fn get_java_endorsed_dirs() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_ENDORSED_DIRS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #JAVA_EXT_DIRS
	/// @deprecated Deprecated without replacement.
	pub fn get_java_ext_dirs() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_EXT_DIRS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_home() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_HOME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_io_tmpdir() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_IO_TMPDIR);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_library_path() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_LIBRARY_PATH);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// <p>
	/// Java 9 and above.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_locale_providers() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_LOCALE_PROVIDERS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_locale_use_old_iso_codes() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_LOCALE_USE_OLD_ISO_CODES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_prefer_ipv4_stack() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NET_PREFER_IPV4_STACK);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_prefer_ipv6_addresses() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NET_PREFER_IPV6_ADDRESSES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_socks_password() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NET_SOCKS_PASSWORD);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_socks_user_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NET_SOCKS_USER_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_use_system_proxies() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NET_USE_SYSTEM_PROXIES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_default_thread_pool_initial_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_INITIAL_SIZE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_default_thread_pool_thread_factory() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_THREAD_FACTORY);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_spi_asynchronous_channel_provider() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NIO_CHANNELS_SPI_ASYNCHRONOUS_CHANNEL_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_spi_selector_provider() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NIO_CHANNELS_SPI_SELECTOR_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_file_spi_default_file_system_provider() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_NIO_FILE_SPI_DEFAULT_FILE_SYSTEM_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_properties_date() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_PROPERTIES_DATE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_protocol_handler_pkgs() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_PROTOCOL_HANDLER_PKGS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_codebase() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_RMI_SERVER_CODEBASE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_host_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_RMI_SERVER_HOST_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_random_ids() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_RMI_SERVER_RANDOM_IDS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_rmi_class_loader_spi() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_RMI_SERVER_RMI_CLASS_LOADER_SPI);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_runtime_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_RUNTIME_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_runtime_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_RUNTIME_VERSION);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_security_auth_login_config() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SECURITY_AUTH_LOGIN_CONFIG);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_security_manager() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SECURITY_MANAGER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_specification_maintenance_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SPECIFICATION_MAINTENANCE_VERSION);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_specification_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SPECIFICATION_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_specification_vendor() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SPECIFICATION_VENDOR);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_specification_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SPECIFICATION_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_SPECIFICATION_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @param defaultValue get this Supplier when the property is empty or throws SecurityException.
	/// @return The system property value or {@code defaultValue} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_specification_version(default_value: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SPECIFICATION_VERSION, default_value);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_SYSTEM_CLASS_LOADER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_system_class_loader() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_SYSTEM_CLASS_LOADER);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_TIME_ZONE_DEFAULT_ZONE_RULES_PROVIDER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_time_zone_default_zone_rules_provider() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_TIME_ZONE_DEFAULT_ZONE_RULES_PROVIDER);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_EXCEPTION_HANDLER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_exception_handler() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_EXCEPTION_HANDLER);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_MAXIMUM_SPARES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_maximum_spares() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_MAXIMUM_SPARES);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_PARALLELISM}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_parallelism() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_PARALLELISM);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_THREAD_FACTORY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_thread_factory() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_THREAD_FACTORY);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CURRENCY_DATA}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_currency_data() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_CURRENCY_DATA);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_LOGGING_CONFIG_CLASS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_logging_config_class() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_LOGGING_CONFIG_CLASS);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_LOGGING_CONFIG_FILE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_logging_config_file() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_LOGGING_CONFIG_FILE);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_LOGGING_SIMPLE_FORMATTER_FORMAT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_logging_simple_formatter_format() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_LOGGING_SIMPLE_FORMATTER_FORMAT);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_PREFS_PREFERENCES_FACTORY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_util_prefs_preferences_factory() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_PREFS_PREFERENCES_FACTORY);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_PROPERTY_RESOURCE_BUNDLE_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_property_resource_bundle_encoding() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_UTIL_PROPERTY_RESOURCE_BUNDLE_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VENDOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vendor() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VENDOR);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VENDOR_URL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vendor_url() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VENDOR_URL);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VENDOR_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_vendor_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VENDOR_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VERSION_DATE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_version_date() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VERSION_DATE);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_INFO}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_info() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VM_INFO);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VM_NAME);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_SPECIFICATION_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_specification_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VM_SPECIFICATION_NAME);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_SPECIFICATION_VENDOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_specification_vendor() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VM_SPECIFICATION_VENDOR);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_SPECIFICATION_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_specification_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VM_SPECIFICATION_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_VENDOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_vendor() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VM_VENDOR);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_VM_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_ACCESSIBILITY_ASSISTIVE_TECHNOLOGIES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_accessibility_assistive_technologies() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVAX_ACCESSIBILITY_ASSISTIVE_TECHNOLOGIES);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_XML_CONFIG_FILE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_xml_config_file() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVA_XML_CONFIG_FILE);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_NET_SSL_SESSION_CACHE_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_net_ssl_session_cache_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVAX_NET_SSL_SESSION_CACHE_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_RMI_SSL_CLIENT_ENABLED_CIPHER_SUITES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_rmi_ssl_client_enabled_cipher_suites() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVAX_RMI_SSL_CLIENT_ENABLED_CIPHER_SUITES);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_RMI_SSL_CLIENT_ENABLED_PROTOCOLS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_rmi_ssl_client_enabled_protocols() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVAX_RMI_SSL_CLIENT_ENABLED_PROTOCOLS);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_SECURITY_AUTH_USE_SUBJECT_CREDS_ONLY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_security_auth_use_subject_creds_only() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVAX_SECURITY_AUTH_USE_SUBJECT_CREDS_ONLY);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_SMART_CARD_IO_TERMINAL_FACTORY_DEFAULT_TYPE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_smart_card_io_terminal_factory_default_type() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JAVAX_SMART_CARD_IO_TERMINAL_FACTORY_DEFAULT_TYPE);
	}

	/// Gets the current value from the system properties map for {@value #JDBC_DRIVERS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdbc_drivers() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDBC_DRIVERS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_AUTH_PROXYING_DISABLED_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_auth_proxying_disabled_schemes() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_AUTH_PROXYING_DISABLED_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_AUTH_TUNNELING_DISABLED_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_auth_tunneling_disabled_schemes() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_AUTH_TUNNELING_DISABLED_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_ALLOW_RESTRICTED_HEADERS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_allow_restricted_headers() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_ALLOW_RESTRICTED_HEADERS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_AUTH_RETRY_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_auth_retry_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_AUTH_RETRY_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_BUF_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_buf_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_BUF_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_CONNECTION_POOL_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_connection_pool_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_CONNECTION_POOL_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_CONNECTION_WINDOW_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_connection_window_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_CONNECTION_WINDOW_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_DISABLE_RETRY_CONNECT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_disable_retry_connect() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_DISABLE_RETRY_CONNECT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_ENABLE_ALL_METHOD_RETRY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_enable_all_method_retry() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_ENABLE_ALL_METHOD_RETRY);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_ENABLE_PUSH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_enable_push() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_ENABLE_PUSH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_HPACK_MAX_HEADER_TABLE_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_hpack_max_header_table_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_HPACK_MAX_HEADER_TABLE_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_HTTP_CLIENT_LOG}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_http_client_log() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_HTTP_CLIENT_LOG);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_keep_alive_timeout() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT_H2}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_keep_alive_timeout_h2() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT_H2);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_MAX_FRAME_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_max_frame_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_MAX_FRAME_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_MAX_STREAMS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_max_streams() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_MAX_STREAMS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_RECEIVE_BUFFER_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_receive_buffer_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_RECEIVE_BUFFER_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_REDIRECTS_RETRY_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_redirects_retry_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_REDIRECTS_RETRY_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_SEND_BUFFER_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_send_buffer_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_SEND_BUFFER_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_WEB_SOCKET_WRITE_BUFFER_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_web_socket_write_buffer_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_WEB_SOCKET_WRITE_BUFFER_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_WINDOW_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_window_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_CLIENT_WINDOW_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_SERVER_MAX_CONNECTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_server_max_connections() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTP_SERVER_MAX_CONNECTIONS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTPS_NEGOTIATE_CBT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_https_negotiate_cbt() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_HTTPS_NEGOTIATE_CBT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_INCLUDE_IN_EXCEPTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_include_in_exceptions() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_INCLUDE_IN_EXCEPTIONS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_INTERNAL_HTTP_CLIENT_DISABLE_HOST_NAME_VERIFICATION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_internal_http_client_disable_host_name_verification() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_INTERNAL_HTTP_CLIENT_DISABLE_HOST_NAME_VERIFICATION);
	}

	/// Gets the current value from the system properties map for {@value #JDK_IO_PERMISSIONS_USE_CANONICAL_PATH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_io_permissions_use_canonical_path() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_IO_PERMISSIONS_USE_CANONICAL_PATH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_JNDI_LDAP_OBJECT_FACTORIES_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_jndi_ldap_object_factories_filter() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_JNDI_LDAP_OBJECT_FACTORIES_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_JNDI_OBJECT_FACTORIES_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_jndi_object_factories_filter() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_JNDI_OBJECT_FACTORIES_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_JNDI_RMI_OBJECT_FACTORIES_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_jndi_rmi_object_factories_filter() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_JNDI_RMI_OBJECT_FACTORIES_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_MAIN}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_main() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_MODULE_MAIN);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_MAIN_CLASS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_main_class() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_MODULE_MAIN_CLASS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_PATH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_path() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_MODULE_PATH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_UPGRADE_PATH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_upgrade_path() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_MODULE_UPGRADE_PATH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_NET_UNIX_DOMAIN_TMPDIR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_net_unix_domain_tmp_dir() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_NET_UNIX_DOMAIN_TMPDIR);
	}

	/// Gets the current value from the system properties map for {@value #JDK_NET_URL_CLASS_PATH_SHOW_IGNORED_CLASS_PATH_ENTRIES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_net_url_class_path_show_ignored_class_path_entries() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_NET_URL_CLASS_PATH_SHOW_IGNORED_CLASS_PATH_ENTRIES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_SERIAL_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_serial_filter() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_SERIAL_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_SERIAL_FILTER_FACTORY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_serial_filter_factory() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_SERIAL_FILTER_FACTORY);
	}

	/// Gets the current value from the system properties map for {@value #JDK_TLS_CLIENT_SIGNATURE_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_tls_client_signature_schemes() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_TLS_CLIENT_SIGNATURE_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_TLS_NAMED_GROUPS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_tls_named_groups() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_TLS_NAMED_GROUPS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_TLS_SERVER_SIGNATURE_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_tls_server_signature_schemes() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_TLS_SERVER_SIGNATURE_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_VIRTUAL_THREAD_SCHEDULER_MAXPOOLSIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_virtual_thread_scheduler_max_pool_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_VIRTUAL_THREAD_SCHEDULER_MAXPOOLSIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_VIRTUAL_THREAD_SCHEDULER_PARALLELISM}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_virtual_thread_scheduler_parallelism() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_VIRTUAL_THREAD_SCHEDULER_PARALLELISM);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_CDATA_CHUNK_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_cdata_chunk_size() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_CDATA_CHUNK_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_DTD_SUPPORT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_dtd_support() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_DTD_SUPPORT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ELEMENT_ATTRIBUTE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_element_attribute_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_ELEMENT_ATTRIBUTE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ENABLE_EXTENSION_FUNCTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_enable_extension_functions() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_ENABLE_EXTENSION_FUNCTIONS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ENTITY_EXPANSION_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_entity_expansion_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_ENTITY_EXPANSION_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ENTITY_REPLACEMENT_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_entity_replacement_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_ENTITY_REPLACEMENT_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_IS_STANDALONE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_is_standalone() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_IS_STANDALONE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_JDK_CATALOG_RESOLVE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_jdk_catalog_resolve() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_JDK_CATALOG_RESOLVE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_ELEMENT_DEPTH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_element_depth() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_MAX_ELEMENT_DEPTH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_GENERAL_ENTITY_SIZE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_general_entity_size_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_MAX_GENERAL_ENTITY_SIZE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_OCCUR_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_occur_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_MAX_OCCUR_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_PARAMETER_ENTITY_SIZE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_parameter_entity_size_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_MAX_PARAMETER_ENTITY_SIZE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_XML_NAME_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_xml_name_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_MAX_XML_NAME_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_OVERRIDE_DEFAULT_PARSER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_override_default_parser() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_OVERRIDE_DEFAULT_PARSER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_RESET_SYMBOL_TABLE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_reset_symbol_table() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_RESET_SYMBOL_TABLE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_TOTAL_ENTITY_SIZE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_total_entity_size_limit() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_TOTAL_ENTITY_SIZE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_XSLTC_IS_STANDALONE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_xsltc_is_standalone() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::JDK_XML_XSLTC_IS_STANDALONE);
	}

	/// Gets the current value from the system properties map for {@value #LINE_SEPARATOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_line_separator() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::LINE_SEPARATOR);
	}

	/// Gets the current value from the system properties map for {@value #LINE_SEPARATOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @param defaultIfAbsent get this Supplier when the property is empty or throws SecurityException.
	/// @return the current value from the system properties map.
	/// @since 3.15.0
	pub fn get_line_separator(default_if_absent: &java::util::function::Supplier) -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::LINE_SEPARATOR, default_if_absent);
	}

	/// Gets the current value for the property named {@code "SimpleClassName.Key"} as a {@code long}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param clazz           The Class to use for the SimpleClassName.
	/// @param key             The subkey.
	/// @param defaultIfAbsent The default value.
	/// @return a long or {@code defaultIfAbsent}'s value.
	/// @see Class#getSimpleName()
	/// @since 3.19.0
	pub fn get_long(clazz: &java::lang::Class, key: &java::lang::String, default_if_absent: &java::util::function::LongSupplier) -> i64 {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_long(&crate::org::apache::commons::lang3::system_properties::SystemProperties::to_key(clazz, key, true), default_if_absent);
	}

	/// Gets the current value for the property named {@code key} as a {@code long}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return a {@code long} or {@code defaultIfAbsent}'s value.
	pub fn get_long(key: &java::lang::String, default_if_absent: &java::util::function::LongSupplier) -> i64 {
		/* final */ let str: String = crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
		return if str == null { if default_if_absent != null { default_if_absent.getAsLong() } else { 0 } } else { Long::parseLong(str) };
	}

	/// Gets the current value from the system properties map for {@value #NATIVE_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_native_encoding() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::NATIVE_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #NETWORK_ADDRESS_CACHE_NEGATIVE_TTL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_network_address_cache_negative_ttl() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::NETWORK_ADDRESS_CACHE_NEGATIVE_TTL);
	}

	/// Gets the current value from the system properties map for {@value #NETWORK_ADDRESS_CACHE_STALE_TTL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_network_address_cache_stale_ttl() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::NETWORK_ADDRESS_CACHE_STALE_TTL);
	}

	/// Gets the current value from the system properties map for {@value #NETWORK_ADDRESS_CACHE_TTL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_network_address_cache_ttl() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::NETWORK_ADDRESS_CACHE_TTL);
	}

	/// Gets the current value from the system properties map for {@value #ORG_JCP_XML_DSIG_SECURE_VALIDATION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_org_jcp_xml_dsig_secure_validation() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::ORG_JCP_XML_DSIG_SECURE_VALIDATION);
	}

	/// Gets the current value from the system properties map for {@value #ORG_OPENJDK_JAVA_UTIL_STREAM_TRIPWIRE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_org_open_jdk_java_util_stream_tripwire() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::ORG_OPENJDK_JAVA_UTIL_STREAM_TRIPWIRE);
	}

	/// Gets the current value from the system properties map for {@value #OS_ARCH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_os_arch() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::OS_ARCH);
	}

	/// Gets the current value from the system properties map for {@value #OS_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_os_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::OS_NAME);
	}

	/// Gets the current value from the system properties map for {@value #OS_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_os_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::OS_VERSION);
	}

	/// Gets the current value for the property named {@code key} as a {@link Path}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return a {@link Path} or {@code defaultIfAbsent}'s value.
	/// @since 3.20.0
	pub fn get_path(key: &java::lang::String, default_if_absent: &java::util::function::Supplier) -> java::nio::file::Path {
		/* final */ let str: String = crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
		return if str == null { if default_if_absent != null { default_if_absent.get() } else { null } } else { Paths::get(str) };
	}

	/// Gets the current value from the system properties map for {@value #PATH_SEPARATOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_path_separator() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::PATH_SEPARATOR);
	}

	/// Gets a System property, defaulting to {@code null} if the property cannot be read.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param property The system property name.
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_property(property: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(property, &Suppliers::nul());
	}

	/// Gets a System property, defaulting to {@code null} if the property cannot be read.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param property        the system property name.
	/// @param defaultIfAbsent use this value when the property is empty or throws SecurityException.
	/// @return the system property value or {@code null} if a security problem occurs.
	fn get_property(property: &java::lang::String, default_if_absent: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(property, || default_if_absent);
	}

	/// Gets a System property, defaulting to {@code null} if the property cannot be read.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param property        the system property name.
	/// @param defaultIfAbsent get this Supplier when the property is empty or throws SecurityException.
	/// @return the system property value or {@code null} if a security problem occurs.
	fn get_property(property: &java::lang::String, default_if_absent: &java::util::function::Supplier) -> java::lang::String {
		let r0 = 'try0: {
			if StringUtils::is_empty(property) {
				return Suppliers::get(default_if_absent);
			}
			return StringUtils::get_if_empty(&System::getProperty(property), default_if_absent);
			break 'try0 Ok(());
		};
		match r0 {
			Err(ignore) if java::lang::instance_of::<SecurityException>(ignore) => {
				// + "'; the SystemUtils property value will default to null.");
				return default_if_absent.get();
			},
			Err(_) => {
				// + "'; the SystemUtils property value will default to null.");
				return default_if_absent.get();
			},
			Ok(_) => {
				return StringUtils::get_if_empty(&System::getProperty(property), default_if_absent);
			}
		}
	}

	/// Gets the current value from the system properties map for {@value #SOCKS_PROXY_HOST}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_socks_proxy_host() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SOCKS_PROXY_HOST);
	}

	/// Gets the current value from the system properties map for {@value #SOCKS_PROXY_PORT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_socks_proxy_port() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SOCKS_PROXY_PORT);
	}

	/// Gets the current value from the system properties map for {@value #SOCKS_PROXY_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_socks_proxy_version() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SOCKS_PROXY_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #STDERR_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_std_err_encoding() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::STDERR_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #STDOUT_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_std_out_encoding() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::STDOUT_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_DRAIN_AMOUNT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_drain_amount() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_NET_HTTP_SERVER_DRAIN_AMOUNT);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_IDLE_INTERVAL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_idle_interval() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_NET_HTTP_SERVER_IDLE_INTERVAL);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_IDLE_CONNECTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_idle_connections() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_NET_HTTP_SERVER_MAX_IDLE_CONNECTIONS);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_REQ_HEADERS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_req_headers() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_NET_HTTP_SERVER_MAX_REQ_HEADERS);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_REQ_TIME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_req_time() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_NET_HTTP_SERVER_MAX_REQ_TIME);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_RSP_TIME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_rsp_time() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_NET_HTTP_SERVER_MAX_RSP_TIME);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_NO_DELAY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_no_delay() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_NET_HTTP_SERVER_NO_DELAY);
	}

	/// Gets the current value from the system properties map for {@value #SUN_SECURITY_KRB5_PRINCIPAL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_security_krb5_principal() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::SUN_SECURITY_KRB5_PRINCIPAL);
	}

	/// Gets the current value from the system properties map for {@value #USER_COUNTRY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_country() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_COUNTRY);
	}

	/// Gets the current value from the system properties map for {@value #USER_DIR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_dir() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_DIR);
	}

	/// Gets the current value from the system properties map for {@value #USER_EXTENSIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_extensions() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_EXTENSIONS);
	}

	/// Gets the current value from the system properties map for {@value #USER_HOME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_home() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_HOME);
	}

	/// Gets the current value from the system properties map for {@value #USER_LANGUAGE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_language() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_LANGUAGE);
	}

	/// Gets the current value from the system properties map for {@value #USER_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_name() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_NAME);
	}

	/// Gets the current value from the system properties map for {@value #USER_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @param defaultValue get this Supplier when the property is empty or throws SecurityException.
	/// @return The system property value or {@code defaultValue} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_name(default_value: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_NAME, default_value);
	}

	/// Gets the current value from the system properties map for {@value #USER_REGION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_region() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_REGION);
	}

	/// Gets the current value from the system properties map for {@value #USER_SCRIPT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_script() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_SCRIPT);
	}

	/// Gets the current value from the system properties map for {@value #USER_TIMEZONE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_timezone() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_TIMEZONE);
	}

	/// Gets the current value from the system properties map for {@value #USER_VARIANT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_variant() -> java::lang::String {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(crate::org::apache::commons::lang3::system_properties::SystemProperties::USER_VARIANT);
	}

	/// Tests whether the given property is set.
	/// <p>
	/// Short-hand for {@code getProperty(property) != null}.
	/// </p>
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code false}.
	/// </p>
	/// @param property the system property name.
	/// @return whether the given property is set.
	/// @since 3.18.0
	pub fn is_property_set(property: &java::lang::String) -> bool {
		return crate::org::apache::commons::lang3::system_properties::SystemProperties::get_property(property) != null;
	}

	fn to_key(clazz: &java::lang::Class, key: &java::lang::String, simple_key: bool) -> java::lang::String {
		return ClassUtils::get_name(clazz, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, simple_key) + "." + key;
	}

	pub fn new() -> crate::org::apache::commons::lang3::system_properties::SystemProperties {
		let mut self_ = SystemProperties;
	// empty
		self_
	}
}