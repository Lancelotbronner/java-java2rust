use java::nio::file::Path;
use java::nio::file::Paths;
use java::util::function::BooleanSupplier;
use java::util::function::IntSupplier;
use java::util::function::LongSupplier;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::function::Suppliers;

/// Accesses current <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Property</a> names and values.
/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
/// @since 3.13.0
pub struct SystemProperties;

impl SystemProperties {
	pub static APPLE_AWT_ENABLE_TEMPLATE_IMAGES: String = "apple.awt.enableTemplateImages";

	pub static AWT_TOOLKIT: String = "awt.toolkit";

	pub static COM_SUN_JNDI_LDAP_OBJECT_TRUST_SERIAL_DATA: String = "com.sun.jndi.ldap.object.trustSerialData";

	pub static COM_SUN_NET_HTTP_SERVER_HTTP_SERVER_PROVIDER: String = "com.sun.net.httpserver.HttpServerProvider";

	pub static FILE_ENCODING: String = "file.encoding";

	pub static FILE_SEPARATOR: String = "file.separator";

	pub static FTP_NON_PROXY_HOST: String = "ftp.nonProxyHosts";

	pub static FTP_PROXY_HOST: String = "ftp.proxyHost";

	pub static FTP_PROXY_PORT: String = "ftp.proxyPort";

	pub static HTTP_AGENT: String = "http.agent";

	pub static HTTP_AUTH_DIGEST_CNONCE_REPEAT: String = "http.auth.digest.cnonceRepeat";

	pub static HTTP_AUTH_DIGEST_RE_ENABLED_ALGORITHMS: String = "http.auth.digest.reEnabledAlgorithms";

	pub static HTTP_AUTH_DIGEST_VALIDATE_PROXY: String = "http.auth.digest.validateProxy";

	pub static HTTP_AUTH_DIGEST_VALIDATE_SERVER: String = "http.auth.digest.validateServer";

	pub static HTTP_AUTH_NTLM_DOMAIN: String = "http.auth.ntlm.domain";

	pub static HTTP_KEEP_ALIVE: String = "http.keepAlive";

	pub static HTTP_KEEP_ALIVE_TIME_PROXY: String = "http.keepAlive.time.proxy";

	pub static HTTP_KEEP_ALIVE_TIME_SERVER: String = "http.keepAlive.time.server";

	pub static HTTP_MAX_CONNECTIONS: String = "http.maxConnections";

	pub static HTTP_MAX_REDIRECTS: String = "http.maxRedirects";

	pub static HTTP_NON_PROXY_HOSTS: String = "http.nonProxyHosts";

	pub static HTTP_PROXY_HOST: String = "http.proxyHost";

	pub static HTTP_PROXY_PORT: String = "http.proxyPort";

	pub static HTTPS_PROXY_HOST: String = "https.proxyHost";

	pub static HTTPS_PROXY_PORT: String = "https.proxyPort";

	pub static JAVA_AWT_FONTS: String = "java.awt.fonts";

	pub static JAVA_AWT_GRAPHICSENV: String = "java.awt.graphicsenv";

	pub static JAVA_AWT_HEADLESS: String = "java.awt.headless";

	pub static JAVA_AWT_PRINTERJOB: String = "java.awt.printerjob";

	pub static JAVA_CLASS_PATH: String = "java.class.path";

	pub static JAVA_CLASS_VERSION: String = "java.class.version";

	pub static JAVA_COMPILER: String = "java.compiler";

	pub static JAVA_CONTENT_HANDLER_PKGS: String = "java.content.handler.pkgs";

	pub static JAVA_ENDORSED_DIRS: String = "java.endorsed.dirs";

	pub static JAVA_EXT_DIRS: String = "java.ext.dirs";

	pub static JAVA_HOME: String = "java.home";

	pub static JAVA_IO_TMPDIR: String = "java.io.tmpdir";

	pub static JAVA_LIBRARY_PATH: String = "java.library.path";

	pub static JAVA_LOCALE_PROVIDERS: String = "java.locale.providers";

	pub static JAVA_LOCALE_USE_OLD_ISO_CODES: String = "java.locale.useOldISOCodes";

	pub static JAVA_NET_PREFER_IPV4_STACK: String = "java.net.preferIPv4Stack";

	pub static JAVA_NET_PREFER_IPV6_ADDRESSES: String = "java.net.preferIPv6Addresses";

	pub static JAVA_NET_SOCKS_PASSWORD: String = "java.net.socks.password";

	pub static JAVA_NET_SOCKS_USER_NAME: String = "java.net.socks.username";

	pub static JAVA_NET_USE_SYSTEM_PROXIES: String = "java.net.useSystemProxies";

	pub static JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_INITIAL_SIZE: String = "java.nio.channels.DefaultThreadPool.initialSize";

	pub static JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_THREAD_FACTORY: String = "java.nio.channels.DefaultThreadPool.threadFactory";

	pub static JAVA_NIO_CHANNELS_SPI_ASYNCHRONOUS_CHANNEL_PROVIDER: String = "java.nio.channels.spi.AsynchronousChannelProvider";

	pub static JAVA_NIO_CHANNELS_SPI_SELECTOR_PROVIDER: String = "java.nio.channels.spi.SelectorProvider";

	pub static JAVA_NIO_FILE_SPI_DEFAULT_FILE_SYSTEM_PROVIDER: String = "java.nio.file.spi.DefaultFileSystemProvider";

	pub static JAVA_PROPERTIES_DATE: String = "java.properties.date";

	pub static JAVA_PROTOCOL_HANDLER_PKGS: String = "java.protocol.handler.pkgs";

	pub static JAVA_RMI_SERVER_CODEBASE: String = "java.rmi.server.codebase";

	pub static JAVA_RMI_SERVER_HOST_NAME: String = "java.rmi.server.hostname";

	pub static JAVA_RMI_SERVER_RANDOM_IDS: String = "java.rmi.server.randomIDs";

	pub static JAVA_RMI_SERVER_RMI_CLASS_LOADER_SPI: String = "java.rmi.server.RMIClassLoaderSpi";

	pub static JAVA_RUNTIME_NAME: String = "java.runtime.name";

	pub static JAVA_RUNTIME_VERSION: String = "java.runtime.version";

	pub static JAVA_SECURITY_AUTH_LOGIN_CONFIG: String = "java.security.auth.login.config";

	pub static JAVA_SECURITY_KERBEROS_CONF: String = "java.security.krb5.conf";

	pub static JAVA_SECURITY_KERBEROS_KDC: String = "java.security.krb5.kdc";

	pub static JAVA_SECURITY_KERBEROS_REALM: String = "java.security.krb5.realm";

	pub static JAVA_SECURITY_DEBUG: String = "java.security.debug";

	pub static JAVA_SECURITY_MANAGER: String = "java.security.manager";

	pub static JAVA_SPECIFICATION_MAINTENANCE_VERSION: String = "java.specification.maintenance.version";

	pub static JAVA_SPECIFICATION_NAME: String = "java.specification.name";

	pub static JAVA_SPECIFICATION_VENDOR: String = "java.specification.vendor";

	pub static JAVA_SPECIFICATION_VERSION: String = "java.specification.version";

	pub static JAVA_SYSTEM_CLASS_LOADER: String = "java.system.class.loader";

	pub static JAVA_TIME_ZONE_DEFAULT_ZONE_RULES_PROVIDER: String = "java.time.zone.DefaultZoneRulesProvider";

	pub static JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_EXCEPTION_HANDLER: String = "java.util.concurrent.ForkJoinPool.common.exceptionHandler";

	pub static JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_MAXIMUM_SPARES: String = "java.util.concurrent.ForkJoinPool.common.maximumSpares";

	pub static JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_PARALLELISM: String = "java.util.concurrent.ForkJoinPool.common.parallelism";

	pub static JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_THREAD_FACTORY: String = "java.util.concurrent.ForkJoinPool.common.threadFactory";

	pub static JAVA_UTIL_CURRENCY_DATA: String = "java.util.currency.data";

	pub static JAVA_UTIL_LOGGING_CONFIG_CLASS: String = "java.util.logging.config.class";

	pub static JAVA_UTIL_LOGGING_CONFIG_FILE: String = "java.util.logging.config.file";

	pub static JAVA_UTIL_LOGGING_SIMPLE_FORMATTER_FORMAT: String = "java.util.logging.simpleformatter.format";

	pub static JAVA_UTIL_PREFS_PREFERENCES_FACTORY: String = "java.util.prefs.PreferencesFactory";

	pub static JAVA_UTIL_PROPERTY_RESOURCE_BUNDLE_ENCODING: String = "java.util.PropertyResourceBundle.encoding";

	pub static JAVA_VENDOR: String = "java.vendor";

	pub static JAVA_VENDOR_URL: String = "java.vendor.url";

	pub static JAVA_VENDOR_VERSION: String = "java.vendor.version";

	pub static JAVA_VERSION: String = "java.version";

	pub static JAVA_VERSION_DATE: String = "java.version.date";

	pub static JAVA_VM_INFO: String = "java.vm.info";

	pub static JAVA_VM_NAME: String = "java.vm.name";

	pub static JAVA_VM_SPECIFICATION_NAME: String = "java.vm.specification.name";

	pub static JAVA_VM_SPECIFICATION_VENDOR: String = "java.vm.specification.vendor";

	pub static JAVA_VM_SPECIFICATION_VERSION: String = "java.vm.specification.version";

	pub static JAVA_VM_VENDOR: String = "java.vm.vendor";

	pub static JAVA_VM_VERSION: String = "java.vm.version";

	pub static JAVA_XML_CONFIG_FILE: String = "java.xml.config.file";

	pub static JAVAX_ACCESSIBILITY_ASSISTIVE_TECHNOLOGIES: String = "javax.accessibility.assistive_technologies";

	pub static JAVAX_NET_SSL_SESSION_CACHE_SIZE: String = "javax.net.ssl.sessionCacheSize";

	pub static JAVAX_RMI_SSL_CLIENT_ENABLED_CIPHER_SUITES: String = "javax.rmi.ssl.client.enabledCipherSuites";

	pub static JAVAX_RMI_SSL_CLIENT_ENABLED_PROTOCOLS: String = "javax.rmi.ssl.client.enabledProtocols";

	pub static JAVAX_SECURITY_AUTH_USE_SUBJECT_CREDS_ONLY: String = "javax.security.auth.useSubjectCredsOnly";

	pub static JAVAX_SMART_CARD_IO_TERMINAL_FACTORY_DEFAULT_TYPE: String = "javax.smartcardio.TerminalFactory.DefaultType";

	pub static JDBC_DRIVERS: String = "jdbc.drivers";

	pub static JDK_HTTP_AUTH_PROXYING_DISABLED_SCHEMES: String = "jdk.http.auth.proxying.disabledSchemes";

	pub static JDK_HTTP_AUTH_TUNNELING_DISABLED_SCHEMES: String = "jdk.http.auth.tunneling.disabledSchemes";

	pub static JDK_HTTP_CLIENT_ALLOW_RESTRICTED_HEADERS: String = "jdk.httpclient.allowRestrictedHeaders";

	pub static JDK_HTTP_CLIENT_AUTH_RETRY_LIMIT: String = "jdk.httpclient.auth.retrylimit";

	pub static JDK_HTTP_CLIENT_BUF_SIZE: String = "jdk.httpclient.bufsize";

	pub static JDK_HTTP_CLIENT_CONNECTION_POOL_SIZE: String = "jdk.httpclient.connectionPoolSize";

	pub static JDK_HTTP_CLIENT_CONNECTION_WINDOW_SIZE: String = "jdk.httpclient.connectionWindowSize";

	pub static JDK_HTTP_CLIENT_DISABLE_RETRY_CONNECT: String = "jdk.httpclient.disableRetryConnect";

	pub static JDK_HTTP_CLIENT_ENABLE_ALL_METHOD_RETRY: String = "jdk.httpclient.enableAllMethodRetry";

	pub static JDK_HTTP_CLIENT_ENABLE_PUSH: String = "jdk.httpclient.enablepush";

	pub static JDK_HTTP_CLIENT_HPACK_MAX_HEADER_TABLE_SIZE: String = "jdk.httpclient.hpack.maxheadertablesize";

	pub static JDK_HTTP_CLIENT_HTTP_CLIENT_LOG: String = "jdk.httpclient.HttpClient.log";

	pub static JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT: String = "jdk.httpclient.keepalive.timeout";

	pub static JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT_H2: String = "jdk.httpclient.keepalive.timeout.h2";

	pub static JDK_HTTP_CLIENT_MAX_FRAME_SIZE: String = "jdk.httpclient.maxframesize";

	pub static JDK_HTTP_CLIENT_MAX_STREAMS: String = "jdk.httpclient.maxstreams";

	pub static JDK_HTTP_CLIENT_RECEIVE_BUFFER_SIZE: String = "jdk.httpclient.receiveBufferSize";

	pub static JDK_HTTP_CLIENT_REDIRECTS_RETRY_LIMIT: String = "jdk.httpclient.redirects.retrylimit";

	pub static JDK_HTTP_CLIENT_SEND_BUFFER_SIZE: String = "jdk.httpclient.sendBufferSize";

	pub static JDK_HTTP_CLIENT_WEB_SOCKET_WRITE_BUFFER_SIZE: String = "jdk.httpclient.websocket.writeBufferSize";

	pub static JDK_HTTP_CLIENT_WINDOW_SIZE: String = "jdk.httpclient.windowsize";

	pub static JDK_HTTP_SERVER_MAX_CONNECTIONS: String = "jdk.httpserver.maxConnections";

	pub static JDK_HTTPS_NEGOTIATE_CBT: String = "jdk.https.negotiate.cbt";

	pub static JDK_INCLUDE_IN_EXCEPTIONS: String = "jdk.includeInExceptions";

	pub static JDK_INTERNAL_HTTP_CLIENT_DISABLE_HOST_NAME_VERIFICATION: String = "jdk.internal.httpclient.disableHostnameVerification";

	pub static JDK_IO_PERMISSIONS_USE_CANONICAL_PATH: String = "jdk.io.permissionsUseCanonicalPath";

	pub static JDK_JNDI_LDAP_OBJECT_FACTORIES_FILTER: String = "jdk.jndi.ldap.object.factoriesFilter";

	pub static JDK_JNDI_OBJECT_FACTORIES_FILTER: String = "jdk.jndi.object.factoriesFilter";

	pub static JDK_JNDI_RMI_OBJECT_FACTORIES_FILTER: String = "jdk.jndi.rmi.object.factoriesFilter";

	pub static JDK_MODULE_MAIN: String = "jdk.module.main";

	pub static JDK_MODULE_MAIN_CLASS: String = "jdk.module.main.class";

	pub static JDK_MODULE_PATH: String = "jdk.module.path";

	pub static JDK_MODULE_UPGRADE_PATH: String = "jdk.module.upgrade.path";

	pub static JDK_NET_UNIX_DOMAIN_TMPDIR: String = "jdk.net.unixdomain.tmpdir";

	pub static JDK_NET_URL_CLASS_PATH_SHOW_IGNORED_CLASS_PATH_ENTRIES: String = "jdk.net.URLClassPath.showIgnoredClassPathEntries";

	pub static JDK_SERIAL_FILTER: String = "jdk.serialFilter";

	pub static JDK_SERIAL_FILTER_FACTORY: String = "jdk.serialFilterFactory";

	pub static JDK_TLS_CLIENT_SIGNATURE_SCHEMES: String = "jdk.tls.client.SignatureSchemes";

	pub static JDK_TLS_NAMED_GROUPS: String = "jdk.tls.namedGroups";

	pub static JDK_TLS_SERVER_SIGNATURE_SCHEMES: String = "jdk.tls.server.SignatureSchemes";

	pub static JDK_VIRTUAL_THREAD_SCHEDULER_MAXPOOLSIZE: String = "jdk.virtualThreadScheduler.maxPoolSize";

	pub static JDK_VIRTUAL_THREAD_SCHEDULER_PARALLELISM: String = "jdk.virtualThreadScheduler.parallelism";

	pub static JDK_XML_CDATA_CHUNK_SIZE: String = "jdk.xml.cdataChunkSize";

	pub static JDK_XML_DTD_SUPPORT: String = "jdk.xml.dtd.support";

	pub static JDK_XML_ELEMENT_ATTRIBUTE_LIMIT: String = "jdk.xml.elementAttributeLimit";

	pub static JDK_XML_ENABLE_EXTENSION_FUNCTIONS: String = "jdk.xml.enableExtensionFunctions";

	pub static JDK_XML_ENTITY_EXPANSION_LIMIT: String = "jdk.xml.entityExpansionLimit";

	pub static JDK_XML_ENTITY_REPLACEMENT_LIMIT: String = "jdk.xml.entityReplacementLimi_t";

	pub static JDK_XML_IS_STANDALONE: String = "jdk.xml.isStandalone";

	pub static JDK_XML_JDK_CATALOG_RESOLVE: String = "jdk.xml.jdkcatalog.resolve";

	pub static JDK_XML_MAX_ELEMENT_DEPTH: String = "jdk.xml.maxElementDepth";

	pub static JDK_XML_MAX_GENERAL_ENTITY_SIZE_LIMIT: String = "jdk.xml.maxGeneralEntitySizeLimit";

	pub static JDK_XML_MAX_OCCUR_LIMIT: String = "jdk.xml.maxOccurLimit";

	pub static JDK_XML_MAX_PARAMETER_ENTITY_SIZE_LIMIT: String = "jdk.xml.maxParameterEntitySizeLimit";

	pub static JDK_XML_MAX_XML_NAME_LIMIT: String = "jdk.xml.maxXMLNameLimit";

	pub static JDK_XML_OVERRIDE_DEFAULT_PARSER: String = "jdk.xml.overrideDefaultParser";

	pub static JDK_XML_RESET_SYMBOL_TABLE: String = "jdk.xml.resetSymbolTable";

	pub static JDK_XML_TOTAL_ENTITY_SIZE_LIMIT: String = "jdk.xml.totalEntitySizeLimit";

	pub static JDK_XML_XSLTC_IS_STANDALONE: String = "jdk.xml.xsltcIsStandalone";

	pub static LINE_SEPARATOR: String = "line.separator";

	pub static NATIVE_ENCODING: String = "native.encoding";

	pub static NETWORK_ADDRESS_CACHE_NEGATIVE_TTL: String = "networkaddress.cache.negative.ttl";

	pub static NETWORK_ADDRESS_CACHE_STALE_TTL: String = "networkaddress.cache.stale.ttl";

	pub static NETWORK_ADDRESS_CACHE_TTL: String = "networkaddress.cache.ttl";

	pub static ORG_JCP_XML_DSIG_SECURE_VALIDATION: String = "org.jcp.xml.dsig.securevalidation";

	pub static ORG_OPENJDK_JAVA_UTIL_STREAM_TRIPWIRE: String = "org.openjdk.java.util.stream.tripwire";

	pub static OS_ARCH: String = "os.arch";

	pub static OS_NAME: String = "os.name";

	pub static OS_VERSION: String = "os.version";

	pub static PATH_SEPARATOR: String = "path.separator";

	pub static SOCKS_PROXY_HOST: String = "socksProxyHost";

	pub static SOCKS_PROXY_PORT: String = "socksProxyPort";

	pub static SOCKS_PROXY_VERSION: String = "socksProxyVersion";

	pub static STDERR_ENCODING: String = "stderr.encoding";

	pub static STDOUT_ENCODING: String = "stdout.encoding";

	pub static SUN_NET_HTTP_SERVER_DRAIN_AMOUNT: String = "sun.net.httpserver.drainAmount";

	pub static SUN_NET_HTTP_SERVER_IDLE_INTERVAL: String = "sun.net.httpserver.idleInterval";

	pub static SUN_NET_HTTP_SERVER_MAX_IDLE_CONNECTIONS: String = "sun.net.httpserver.maxIdleConnections";

	pub static SUN_NET_HTTP_SERVER_MAX_REQ_HEADERS: String = "sun.net.httpserver.maxReqHeaders";

	pub static SUN_NET_HTTP_SERVER_MAX_REQ_TIME: String = "sun.net.httpserver.maxReqTime";

	pub static SUN_NET_HTTP_SERVER_MAX_RSP_TIME: String = "sun.net.httpserver.maxRspTime";

	pub static SUN_NET_HTTP_SERVER_NO_DELAY: String = "sun.net.httpserver.nodelay";

	pub static SUN_SECURITY_KRB5_PRINCIPAL: String = "sun.security.krb5.principal";

	pub static USER_COUNTRY: String = "user.country";

	pub static USER_DIR: String = "user.dir";

	pub static USER_EXTENSIONS: String = "user.extensions";

	pub static USER_HOME: String = "user.home";

	pub static USER_LANGUAGE: String = "user.language";

	pub static USER_NAME: String = "user.name";

	pub static USER_REGION: String = "user.region";

	pub static USER_SCRIPT: String = "user.script";

	pub static USER_TIMEZONE: String = "user.timezone";

	pub static USER_VARIANT: String = "user.variant";

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_apple_awt_enable_template_images() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.APPLE_AWT_ENABLE_TEMPLATE_IMAGES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #AWT_TOOLKIT
	/// @deprecated Deprecated without replacement.
	pub fn get_awt_toolkit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.AWT_TOOLKIT);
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
	pub fn get_boolean(clazz: &/* Java */ java::lang::Class /**/, key: String, default_if_absent: &/* Java */ java::util::function::BooleanSupplier /**/) -> bool {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_boolean(&org::apache::commons::lang3::system_properties::SystemProperties::to_key(clazz, key, true), default_if_absent);
	}

	/// Gets the current value for the property named {@code key} as a {@code boolean}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return a {@code boolean} or {@code defaultIfAbsent}'s value.
	pub fn get_boolean(key: String, default_if_absent: &/* Java */ java::util::function::BooleanSupplier /**/) -> bool {
		/* final */ let str: String = org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
		return if str == null { default_if_absent != null && default_if_absent.getAsBoolean() } else { Boolean::parseBoolean(str) };
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_com_sun_jndi_ldap_object_trust_serial_data() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.COM_SUN_JNDI_LDAP_OBJECT_TRUST_SERIAL_DATA);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_com_sun_net_http_server_http_server_provider() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.COM_SUN_NET_HTTP_SERVER_HTTP_SERVER_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_file_encoding() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.FILE_ENCODING);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_file_separator() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.FILE_SEPARATOR);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_ftp_non_proxy_host() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.FTP_NON_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_ftp_proxy_host() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.FTP_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_ftp_proxy_port() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.FTP_PROXY_PORT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_agent() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_AGENT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_cnonce_repeat() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_AUTH_DIGEST_CNONCE_REPEAT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_reenabled_algorithms() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_AUTH_DIGEST_RE_ENABLED_ALGORITHMS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_validate_proxy() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_AUTH_DIGEST_VALIDATE_PROXY);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_digest_validate_server() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_AUTH_DIGEST_VALIDATE_SERVER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_auth_ntlm_domain() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_AUTH_NTLM_DOMAIN);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_keep_alive() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_KEEP_ALIVE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_keep_alive_time_proxy() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_KEEP_ALIVE_TIME_PROXY);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_keep_alive_time_server() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_KEEP_ALIVE_TIME_SERVER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_max_connections() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_MAX_CONNECTIONS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_max_redirects() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_MAX_REDIRECTS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_non_proxy_hosts() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_NON_PROXY_HOSTS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_proxy_host() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_http_proxy_port() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTP_PROXY_PORT);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_https_proxy_host() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTPS_PROXY_HOST);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_https_proxy_port() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.HTTPS_PROXY_PORT);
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
	pub fn get_int(clazz: &/* Java */ java::lang::Class /**/, key: String, default_if_absent: &/* Java */ java::util::function::IntSupplier /**/) -> i32 {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_int(&org::apache::commons::lang3::system_properties::SystemProperties::to_key(clazz, key, true), default_if_absent);
	}

	/// Gets the current value for the property named {@code key} as an {@code int}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return an {@code int} or {@code defaultIfAbsent}'s value.
	pub fn get_int(key: String, default_if_absent: &/* Java */ java::util::function::IntSupplier /**/) -> i32 {
		/* final */ let str: String = org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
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
	pub fn get_java_awt_fonts() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_AWT_FONTS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @deprecated Deprecated without replacement.
	pub fn get_java_awt_graphicsenv() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_AWT_GRAPHICSENV);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #JAVA_AWT_HEADLESS
	/// @deprecated Deprecated without replacement.
	pub fn get_java_awt_headless() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_AWT_HEADLESS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #JAVA_AWT_PRINTERJOB
	/// @deprecated Deprecated without replacement.
	pub fn get_java_awt_printerjob() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_AWT_PRINTERJOB);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">java.class.path</a>
	/// @see #JAVA_CLASS_PATH
	pub fn get_java_class_path() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_CLASS_PATH);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_class_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_CLASS_VERSION);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://bugs.openjdk.org/browse/JDK-8305998">JDK-8305998</a>
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @deprecated Deprecated without replacement.
	pub fn get_java_compiler() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_COMPILER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_content_handler_pkgs() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_CONTENT_HANDLER_PKGS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @deprecated Deprecated without replacement.
	pub fn get_java_endorsed_dirs() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_ENDORSED_DIRS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @see <a href="https://docs.oracle.com/en/java/javase/25/docs/api/system-properties.html">System Properties</a>
	/// @see #JAVA_EXT_DIRS
	/// @deprecated Deprecated without replacement.
	pub fn get_java_ext_dirs() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_EXT_DIRS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_home() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_HOME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_io_tmpdir() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_IO_TMPDIR);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_library_path() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_LIBRARY_PATH);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// <p>
	/// Java 9 and above.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_locale_providers() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_LOCALE_PROVIDERS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_locale_use_old_iso_codes() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_LOCALE_USE_OLD_ISO_CODES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_prefer_ipv4_stack() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NET_PREFER_IPV4_STACK);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_prefer_ipv6_addresses() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NET_PREFER_IPV6_ADDRESSES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_socks_password() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NET_SOCKS_PASSWORD);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_socks_user_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NET_SOCKS_USER_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_net_use_system_proxies() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NET_USE_SYSTEM_PROXIES);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_default_thread_pool_initial_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_INITIAL_SIZE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_default_thread_pool_thread_factory() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NIO_CHANNELS_DEFAULT_THREAD_POOL_THREAD_FACTORY);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_spi_asynchronous_channel_provider() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NIO_CHANNELS_SPI_ASYNCHRONOUS_CHANNEL_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_channels_spi_selector_provider() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NIO_CHANNELS_SPI_SELECTOR_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_nio_file_spi_default_file_system_provider() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_NIO_FILE_SPI_DEFAULT_FILE_SYSTEM_PROVIDER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_properties_date() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_PROPERTIES_DATE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_protocol_handler_pkgs() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_PROTOCOL_HANDLER_PKGS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_codebase() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_RMI_SERVER_CODEBASE);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_host_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_RMI_SERVER_HOST_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_random_ids() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_RMI_SERVER_RANDOM_IDS);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_rmi_server_rmi_class_loader_spi() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_RMI_SERVER_RMI_CLASS_LOADER_SPI);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_runtime_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_RUNTIME_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_runtime_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_RUNTIME_VERSION);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_security_auth_login_config() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SECURITY_AUTH_LOGIN_CONFIG);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_security_manager() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SECURITY_MANAGER);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_specification_maintenance_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SPECIFICATION_MAINTENANCE_VERSION);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_specification_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SPECIFICATION_NAME);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_specification_vendor() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SPECIFICATION_VENDOR);
	}

	/// Gets the current value from the system properties map.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_specification_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SPECIFICATION_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_SPECIFICATION_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @param defaultValue get this Supplier when the property is empty or throws SecurityException.
	/// @return The system property value or {@code defaultValue} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_specification_version(default_value: String) -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SPECIFICATION_VERSION, default_value);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_SYSTEM_CLASS_LOADER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_system_class_loader() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_SYSTEM_CLASS_LOADER);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_TIME_ZONE_DEFAULT_ZONE_RULES_PROVIDER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_time_zone_default_zone_rules_provider() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_TIME_ZONE_DEFAULT_ZONE_RULES_PROVIDER);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_EXCEPTION_HANDLER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_exception_handler() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_EXCEPTION_HANDLER);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_MAXIMUM_SPARES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_maximum_spares() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_MAXIMUM_SPARES);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_PARALLELISM}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_parallelism() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_PARALLELISM);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_THREAD_FACTORY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_concurrent_fork_join_pool_common_thread_factory() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_CONCURRENT_FORK_JOIN_POOL_COMMON_THREAD_FACTORY);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_CURRENCY_DATA}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_currency_data() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_CURRENCY_DATA);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_LOGGING_CONFIG_CLASS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_logging_config_class() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_LOGGING_CONFIG_CLASS);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_LOGGING_CONFIG_FILE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_logging_config_file() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_LOGGING_CONFIG_FILE);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_LOGGING_SIMPLE_FORMATTER_FORMAT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_logging_simple_formatter_format() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_LOGGING_SIMPLE_FORMATTER_FORMAT);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_PREFS_PREFERENCES_FACTORY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_util_prefs_preferences_factory() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_PREFS_PREFERENCES_FACTORY);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_UTIL_PROPERTY_RESOURCE_BUNDLE_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_util_property_resource_bundle_encoding() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_UTIL_PROPERTY_RESOURCE_BUNDLE_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VENDOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vendor() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VENDOR);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VENDOR_URL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vendor_url() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VENDOR_URL);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VENDOR_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_vendor_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VENDOR_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VERSION_DATE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_version_date() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VERSION_DATE);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_INFO}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_info() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VM_INFO);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VM_NAME);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_SPECIFICATION_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_specification_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VM_SPECIFICATION_NAME);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_SPECIFICATION_VENDOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_specification_vendor() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VM_SPECIFICATION_VENDOR);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_SPECIFICATION_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_specification_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VM_SPECIFICATION_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_VENDOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_vendor() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VM_VENDOR);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_VM_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_java_vm_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_VM_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_ACCESSIBILITY_ASSISTIVE_TECHNOLOGIES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_accessibility_assistive_technologies() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVAX_ACCESSIBILITY_ASSISTIVE_TECHNOLOGIES);
	}

	/// Gets the current value from the system properties map for {@value #JAVA_XML_CONFIG_FILE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_java_xml_config_file() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVA_XML_CONFIG_FILE);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_NET_SSL_SESSION_CACHE_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_net_ssl_session_cache_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVAX_NET_SSL_SESSION_CACHE_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_RMI_SSL_CLIENT_ENABLED_CIPHER_SUITES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_rmi_ssl_client_enabled_cipher_suites() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVAX_RMI_SSL_CLIENT_ENABLED_CIPHER_SUITES);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_RMI_SSL_CLIENT_ENABLED_PROTOCOLS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_rmi_ssl_client_enabled_protocols() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVAX_RMI_SSL_CLIENT_ENABLED_PROTOCOLS);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_SECURITY_AUTH_USE_SUBJECT_CREDS_ONLY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_security_auth_use_subject_creds_only() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVAX_SECURITY_AUTH_USE_SUBJECT_CREDS_ONLY);
	}

	/// Gets the current value from the system properties map for {@value #JAVAX_SMART_CARD_IO_TERMINAL_FACTORY_DEFAULT_TYPE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_javax_smart_card_io_terminal_factory_default_type() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JAVAX_SMART_CARD_IO_TERMINAL_FACTORY_DEFAULT_TYPE);
	}

	/// Gets the current value from the system properties map for {@value #JDBC_DRIVERS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdbc_drivers() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDBC_DRIVERS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_AUTH_PROXYING_DISABLED_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_auth_proxying_disabled_schemes() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_AUTH_PROXYING_DISABLED_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_AUTH_TUNNELING_DISABLED_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_auth_tunneling_disabled_schemes() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_AUTH_TUNNELING_DISABLED_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_ALLOW_RESTRICTED_HEADERS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_allow_restricted_headers() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_ALLOW_RESTRICTED_HEADERS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_AUTH_RETRY_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_auth_retry_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_AUTH_RETRY_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_BUF_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_buf_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_BUF_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_CONNECTION_POOL_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_connection_pool_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_CONNECTION_POOL_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_CONNECTION_WINDOW_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_connection_window_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_CONNECTION_WINDOW_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_DISABLE_RETRY_CONNECT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_disable_retry_connect() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_DISABLE_RETRY_CONNECT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_ENABLE_ALL_METHOD_RETRY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_enable_all_method_retry() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_ENABLE_ALL_METHOD_RETRY);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_ENABLE_PUSH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_enable_push() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_ENABLE_PUSH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_HPACK_MAX_HEADER_TABLE_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_hpack_max_header_table_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_HPACK_MAX_HEADER_TABLE_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_HTTP_CLIENT_LOG}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_http_client_log() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_HTTP_CLIENT_LOG);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_keep_alive_timeout() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT_H2}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_keep_alive_timeout_h2() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_KEEP_ALIVE_TIMEOUT_H2);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_MAX_FRAME_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_max_frame_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_MAX_FRAME_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_MAX_STREAMS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_max_streams() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_MAX_STREAMS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_RECEIVE_BUFFER_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_receive_buffer_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_RECEIVE_BUFFER_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_REDIRECTS_RETRY_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_redirects_retry_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_REDIRECTS_RETRY_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_SEND_BUFFER_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_send_buffer_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_SEND_BUFFER_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_WEB_SOCKET_WRITE_BUFFER_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_web_socket_write_buffer_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_WEB_SOCKET_WRITE_BUFFER_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_CLIENT_WINDOW_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_client_window_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_CLIENT_WINDOW_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTP_SERVER_MAX_CONNECTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_http_server_max_connections() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTP_SERVER_MAX_CONNECTIONS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_HTTPS_NEGOTIATE_CBT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_https_negotiate_cbt() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_HTTPS_NEGOTIATE_CBT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_INCLUDE_IN_EXCEPTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_include_in_exceptions() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_INCLUDE_IN_EXCEPTIONS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_INTERNAL_HTTP_CLIENT_DISABLE_HOST_NAME_VERIFICATION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_internal_http_client_disable_host_name_verification() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_INTERNAL_HTTP_CLIENT_DISABLE_HOST_NAME_VERIFICATION);
	}

	/// Gets the current value from the system properties map for {@value #JDK_IO_PERMISSIONS_USE_CANONICAL_PATH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_io_permissions_use_canonical_path() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_IO_PERMISSIONS_USE_CANONICAL_PATH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_JNDI_LDAP_OBJECT_FACTORIES_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_jndi_ldap_object_factories_filter() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_JNDI_LDAP_OBJECT_FACTORIES_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_JNDI_OBJECT_FACTORIES_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_jndi_object_factories_filter() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_JNDI_OBJECT_FACTORIES_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_JNDI_RMI_OBJECT_FACTORIES_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_jndi_rmi_object_factories_filter() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_JNDI_RMI_OBJECT_FACTORIES_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_MAIN}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_main() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_MODULE_MAIN);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_MAIN_CLASS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_main_class() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_MODULE_MAIN_CLASS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_PATH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_path() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_MODULE_PATH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_MODULE_UPGRADE_PATH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_module_upgrade_path() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_MODULE_UPGRADE_PATH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_NET_UNIX_DOMAIN_TMPDIR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_net_unix_domain_tmp_dir() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_NET_UNIX_DOMAIN_TMPDIR);
	}

	/// Gets the current value from the system properties map for {@value #JDK_NET_URL_CLASS_PATH_SHOW_IGNORED_CLASS_PATH_ENTRIES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_net_url_class_path_show_ignored_class_path_entries() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_NET_URL_CLASS_PATH_SHOW_IGNORED_CLASS_PATH_ENTRIES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_SERIAL_FILTER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_serial_filter() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_SERIAL_FILTER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_SERIAL_FILTER_FACTORY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_serial_filter_factory() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_SERIAL_FILTER_FACTORY);
	}

	/// Gets the current value from the system properties map for {@value #JDK_TLS_CLIENT_SIGNATURE_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_tls_client_signature_schemes() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_TLS_CLIENT_SIGNATURE_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_TLS_NAMED_GROUPS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_tls_named_groups() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_TLS_NAMED_GROUPS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_TLS_SERVER_SIGNATURE_SCHEMES}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_tls_server_signature_schemes() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_TLS_SERVER_SIGNATURE_SCHEMES);
	}

	/// Gets the current value from the system properties map for {@value #JDK_VIRTUAL_THREAD_SCHEDULER_MAXPOOLSIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_virtual_thread_scheduler_max_pool_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_VIRTUAL_THREAD_SCHEDULER_MAXPOOLSIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_VIRTUAL_THREAD_SCHEDULER_PARALLELISM}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_virtual_thread_scheduler_parallelism() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_VIRTUAL_THREAD_SCHEDULER_PARALLELISM);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_CDATA_CHUNK_SIZE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_cdata_chunk_size() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_CDATA_CHUNK_SIZE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_DTD_SUPPORT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_dtd_support() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_DTD_SUPPORT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ELEMENT_ATTRIBUTE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_element_attribute_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_ELEMENT_ATTRIBUTE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ENABLE_EXTENSION_FUNCTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_enable_extension_functions() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_ENABLE_EXTENSION_FUNCTIONS);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ENTITY_EXPANSION_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_entity_expansion_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_ENTITY_EXPANSION_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_ENTITY_REPLACEMENT_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_entity_replacement_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_ENTITY_REPLACEMENT_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_IS_STANDALONE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_is_standalone() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_IS_STANDALONE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_JDK_CATALOG_RESOLVE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_jdk_catalog_resolve() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_JDK_CATALOG_RESOLVE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_ELEMENT_DEPTH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_element_depth() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_MAX_ELEMENT_DEPTH);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_GENERAL_ENTITY_SIZE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_general_entity_size_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_MAX_GENERAL_ENTITY_SIZE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_OCCUR_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_occur_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_MAX_OCCUR_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_PARAMETER_ENTITY_SIZE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_parameter_entity_size_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_MAX_PARAMETER_ENTITY_SIZE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_MAX_XML_NAME_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_max_xml_name_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_MAX_XML_NAME_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_OVERRIDE_DEFAULT_PARSER}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_override_default_parser() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_OVERRIDE_DEFAULT_PARSER);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_RESET_SYMBOL_TABLE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_reset_symbol_table() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_RESET_SYMBOL_TABLE);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_TOTAL_ENTITY_SIZE_LIMIT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_total_entity_size_limit() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_TOTAL_ENTITY_SIZE_LIMIT);
	}

	/// Gets the current value from the system properties map for {@value #JDK_XML_XSLTC_IS_STANDALONE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_jdk_xml_xsltc_is_standalone() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.JDK_XML_XSLTC_IS_STANDALONE);
	}

	/// Gets the current value from the system properties map for {@value #LINE_SEPARATOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_line_separator() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.LINE_SEPARATOR);
	}

	/// Gets the current value from the system properties map for {@value #LINE_SEPARATOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @param defaultIfAbsent get this Supplier when the property is empty or throws SecurityException.
	/// @return the current value from the system properties map.
	/// @since 3.15.0
	pub fn get_line_separator(default_if_absent: &/* Java */ java::util::function::Supplier /**/) -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.LINE_SEPARATOR, default_if_absent);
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
	pub fn get_long(clazz: &/* Java */ java::lang::Class /**/, key: String, default_if_absent: &/* Java */ java::util::function::LongSupplier /**/) -> i64 {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_long(&org::apache::commons::lang3::system_properties::SystemProperties::to_key(clazz, key, true), default_if_absent);
	}

	/// Gets the current value for the property named {@code key} as a {@code long}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return a {@code long} or {@code defaultIfAbsent}'s value.
	pub fn get_long(key: String, default_if_absent: &/* Java */ java::util::function::LongSupplier /**/) -> i64 {
		/* final */ let str: String = org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
		return if str == null { if default_if_absent != null { default_if_absent.getAsLong() } else { 0 } } else { Long::parseLong(str) };
	}

	/// Gets the current value from the system properties map for {@value #NATIVE_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_native_encoding() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.NATIVE_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #NETWORK_ADDRESS_CACHE_NEGATIVE_TTL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_network_address_cache_negative_ttl() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.NETWORK_ADDRESS_CACHE_NEGATIVE_TTL);
	}

	/// Gets the current value from the system properties map for {@value #NETWORK_ADDRESS_CACHE_STALE_TTL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_network_address_cache_stale_ttl() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.NETWORK_ADDRESS_CACHE_STALE_TTL);
	}

	/// Gets the current value from the system properties map for {@value #NETWORK_ADDRESS_CACHE_TTL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_network_address_cache_ttl() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.NETWORK_ADDRESS_CACHE_TTL);
	}

	/// Gets the current value from the system properties map for {@value #ORG_JCP_XML_DSIG_SECURE_VALIDATION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_org_jcp_xml_dsig_secure_validation() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.ORG_JCP_XML_DSIG_SECURE_VALIDATION);
	}

	/// Gets the current value from the system properties map for {@value #ORG_OPENJDK_JAVA_UTIL_STREAM_TRIPWIRE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_org_open_jdk_java_util_stream_tripwire() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.ORG_OPENJDK_JAVA_UTIL_STREAM_TRIPWIRE);
	}

	/// Gets the current value from the system properties map for {@value #OS_ARCH}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_os_arch() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.OS_ARCH);
	}

	/// Gets the current value from the system properties map for {@value #OS_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_os_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.OS_NAME);
	}

	/// Gets the current value from the system properties map for {@value #OS_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_os_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.OS_VERSION);
	}

	/// Gets the current value for the property named {@code key} as a {@link Path}.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param key             The key.
	/// @param defaultIfAbsent The default value.
	/// @return a {@link Path} or {@code defaultIfAbsent}'s value.
	/// @since 3.20.0
	pub fn get_path(key: String, default_if_absent: &/* Java */ java::util::function::Supplier /**/) -> /* Java */ java::nio::file::Path /**/ {
		/* final */ let str: String = org::apache::commons::lang3::system_properties::SystemProperties::get_property(key);
		return if str == null { if default_if_absent != null { default_if_absent.get() } else { null } } else { Paths::get(str) };
	}

	/// Gets the current value from the system properties map for {@value #PATH_SEPARATOR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_path_separator() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.PATH_SEPARATOR);
	}

	/// Gets a System property, defaulting to {@code null} if the property cannot be read.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param property The system property name.
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_property(property: String) -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(property, &Suppliers::nul());
	}

	/// Gets a System property, defaulting to {@code null} if the property cannot be read.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param property        the system property name.
	/// @param defaultIfAbsent use this value when the property is empty or throws SecurityException.
	/// @return the system property value or {@code null} if a security problem occurs.
	fn get_property(property: String, default_if_absent: String) -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(property, || default_if_absent);
	}

	/// Gets a System property, defaulting to {@code null} if the property cannot be read.
	/// <p>
	/// If a {@link SecurityException} is caught, the return value is {@code null}.
	/// </p>
	/// @param property        the system property name.
	/// @param defaultIfAbsent get this Supplier when the property is empty or throws SecurityException.
	/// @return the system property value or {@code null} if a security problem occurs.
	fn get_property(property: String, default_if_absent: &/* Java */ java::util::function::Supplier /**/) -> String {
		let r0 = 'try0: {
			if StringUtils::is_empty(property) {
				return Suppliers::get(default_if_absent);
			}
			return StringUtils::get_if_empty(&System::getProperty(property), default_if_absent);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ SecurityException) => {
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
	pub fn get_socks_proxy_host() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SOCKS_PROXY_HOST);
	}

	/// Gets the current value from the system properties map for {@value #SOCKS_PROXY_PORT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_socks_proxy_port() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SOCKS_PROXY_PORT);
	}

	/// Gets the current value from the system properties map for {@value #SOCKS_PROXY_VERSION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_socks_proxy_version() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SOCKS_PROXY_VERSION);
	}

	/// Gets the current value from the system properties map for {@value #STDERR_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_std_err_encoding() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.STDERR_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #STDOUT_ENCODING}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_std_out_encoding() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.STDOUT_ENCODING);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_DRAIN_AMOUNT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_drain_amount() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_NET_HTTP_SERVER_DRAIN_AMOUNT);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_IDLE_INTERVAL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_idle_interval() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_NET_HTTP_SERVER_IDLE_INTERVAL);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_IDLE_CONNECTIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_idle_connections() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_NET_HTTP_SERVER_MAX_IDLE_CONNECTIONS);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_REQ_HEADERS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_req_headers() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_NET_HTTP_SERVER_MAX_REQ_HEADERS);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_REQ_TIME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_req_time() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_NET_HTTP_SERVER_MAX_REQ_TIME);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_MAX_RSP_TIME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_max_rsp_time() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_NET_HTTP_SERVER_MAX_RSP_TIME);
	}

	/// Gets the current value from the system properties map for {@value #SUN_NET_HTTP_SERVER_NO_DELAY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_net_http_server_no_delay() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_NET_HTTP_SERVER_NO_DELAY);
	}

	/// Gets the current value from the system properties map for {@value #SUN_SECURITY_KRB5_PRINCIPAL}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_sun_security_krb5_principal() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.SUN_SECURITY_KRB5_PRINCIPAL);
	}

	/// Gets the current value from the system properties map for {@value #USER_COUNTRY}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_country() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_COUNTRY);
	}

	/// Gets the current value from the system properties map for {@value #USER_DIR}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_dir() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_DIR);
	}

	/// Gets the current value from the system properties map for {@value #USER_EXTENSIONS}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_extensions() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_EXTENSIONS);
	}

	/// Gets the current value from the system properties map for {@value #USER_HOME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_home() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_HOME);
	}

	/// Gets the current value from the system properties map for {@value #USER_LANGUAGE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_language() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_LANGUAGE);
	}

	/// Gets the current value from the system properties map for {@value #USER_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_name() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_NAME);
	}

	/// Gets the current value from the system properties map for {@value #USER_NAME}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @param defaultValue get this Supplier when the property is empty or throws SecurityException.
	/// @return The system property value or {@code defaultValue} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_name(default_value: String) -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_NAME, default_value);
	}

	/// Gets the current value from the system properties map for {@value #USER_REGION}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_region() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_REGION);
	}

	/// Gets the current value from the system properties map for {@value #USER_SCRIPT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_script() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_SCRIPT);
	}

	/// Gets the current value from the system properties map for {@value #USER_TIMEZONE}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	pub fn get_user_timezone() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_TIMEZONE);
	}

	/// Gets the current value from the system properties map for {@value #USER_VARIANT}.
	/// <p>
	/// Returns {@code null} if the property cannot be read due to a {@link SecurityException}.
	/// </p>
	/// @return The system property value or {@code null} if the property is absent or a security problem occurs.
	/// @since 3.15.0
	pub fn get_user_variant() -> String {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(self.USER_VARIANT);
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
	pub fn is_property_set(property: String) -> bool {
		return org::apache::commons::lang3::system_properties::SystemProperties::get_property(property) != null;
	}

	fn to_key(clazz: &/* Java */ java::lang::Class /**/, key: String, simple_key: bool) -> String {
		return format!("{a0 = ClassUtils::get_name(clazz, StringUtils::EMPTY, simple_key)}.{key}");
	}

	pub fn new() -> org::apache::commons::lang3::system_properties::SystemProperties {// empty
	}
}