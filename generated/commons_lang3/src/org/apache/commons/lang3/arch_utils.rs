use java::util::HashMap;
use java::util::Map;
use crate::org::apache::commons::lang3::arch::processor::Processor;
use crate::org::apache::commons::lang3::stream::streams::Streams;

/// Provides methods for identifying the architecture of the current JVM based on the {@code "os.arch"} system property.
/// <p>
/// Important: The {@code "os.arch"} system property returns the architecture used by the JVM not of the operating system.
/// </p>
/// @since 3.6
pub struct ArchUtils;

impl ArchUtils {
	// init {  // Rust has no static initializer
	// 	crate::org::apache::commons::lang3::arch_utils::ARCH_TO_PROCESSOR = HashMap::new();
	// 	crate::org::apache::commons::lang3::arch_utils::ArchUtils::init();
	// }

	/// Adds the given {@link Processor} with the given key {@link String} to the map.
	/// @param key       The key as {@link String}.
	/// @param processor The {@link Processor} to add.
	/// @throws IllegalStateException If the key already exists.
	fn add_processor(key: &java::lang::String, processor: &crate::org::apache::commons::lang3::arch::processor::Processor) /* thrown(java.lang.IllegalStateException) */ {
		if crate::org::apache::commons::lang3::arch_utils::ARCH_TO_PROCESSOR.containsKey(key) {
			return Err(IllegalStateException::new("Key " + key + " already exists in processor map"));
		}
		crate::org::apache::commons::lang3::arch_utils::ARCH_TO_PROCESSOR.put(key, processor);
	}

	/// Adds the given {@link Processor} with the given keys to the map.
	/// @param keys      The keys.
	/// @param processor The {@link Processor} to add.
	/// @throws IllegalStateException If the key already exists.
	fn add_processors(processor: &crate::org::apache::commons::lang3::arch::processor::Processor, keys: &[java::lang::String]) /* thrown(java.lang.IllegalStateException) */ {
		Streams::of(keys).forEach(|e| crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processor(e, processor)?);
	}

	/// Gets a {@link Processor} object of the current JVM.
	/// <p>
	/// Important: The {@code "os.arch"} system property returns the architecture used by the JVM not of the operating system.
	/// </p>
	/// @return A {@link Processor} when supported, else {@code null}.
	pub fn get_processor() -> crate::org::apache::commons::lang3::arch::processor::Processor {
		return crate::org::apache::commons::lang3::arch_utils::ArchUtils::get_processor(&SystemProperties::get_os_arch());
	}

	/// Gets a {@link Processor} object the given value {@link String}. The {@link String} must be like a value returned by the {@code "os.arch"} system
	/// property.
	/// @param value A {@link String} like a value returned by the {@code os.arch} System Property.
	/// @return A {@link Processor} when it exists, else {@code null}.
	pub fn get_processor(value: &java::lang::String) -> crate::org::apache::commons::lang3::arch::processor::Processor {
		return crate::org::apache::commons::lang3::arch_utils::ARCH_TO_PROCESSOR.get(value);
	}

	fn init() {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__x86_32_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__x86_64_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__i_a64_32_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__i_a64_64_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__p_p_c_32_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__p_p_c_64_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__aarch_64_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__r_i_s_c_v_32_bit();
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::init__r_i_s_c_v_64_bit();
	}

	fn init__aarch_64_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit64, crate::org::apache::commons::lang3::arch::processor::Type::Aarch64), "aarch64")?;
	}

	fn init__i_a64_32_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit32, crate::org::apache::commons::lang3::arch::processor::Type::Ia64), "ia64_32", "ia64n")?;
	}

	fn init__i_a64_64_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit64, crate::org::apache::commons::lang3::arch::processor::Type::Ia64), "ia64", "ia64w")?;
	}

	fn init__p_p_c_32_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit32, crate::org::apache::commons::lang3::arch::processor::Type::Ppc), "ppc", "power", "powerpc", "power_pc", "power_rs")?;
	}

	fn init__p_p_c_64_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit64, crate::org::apache::commons::lang3::arch::processor::Type::Ppc), "ppc64", "power64", "powerpc64", "power_pc64", "power_rs64")?;
	}

	fn init__r_i_s_c_v_32_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit32, crate::org::apache::commons::lang3::arch::processor::Type::RiscV), "riscv32")?;
	}

	fn init__r_i_s_c_v_64_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit64, crate::org::apache::commons::lang3::arch::processor::Type::RiscV), "riscv64")?;
	}

	fn init__x86_32_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit32, crate::org::apache::commons::lang3::arch::processor::Type::X86), "x86", "i386", "i486", "i586", "i686", "pentium")?;
	}

	fn init__x86_64_bit() /* thrown(java.lang.IllegalStateException) */ {
		crate::org::apache::commons::lang3::arch_utils::ArchUtils::add_processors(Processor::new(crate::org::apache::commons::lang3::arch::processor::Arch::Bit64, crate::org::apache::commons::lang3::arch::processor::Type::X86), "x86_64", "amd64", "em64t", "universal")?;
	}

	pub fn new() -> crate::org::apache::commons::lang3::arch_utils::ArchUtils {
		let mut self_ = ArchUtils;
	// empty
		self_
	}
}

static ARCH_TO_PROCESSOR: java::util::Map;