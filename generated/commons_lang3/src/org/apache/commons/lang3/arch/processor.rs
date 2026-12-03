/// The {@link Processor} represents a microprocessor and defines
/// some properties like architecture and type of the microprocessor.
/// @since 3.6
pub struct Processor {
	arch: crate::org::apache::commons::lang3::arch::processor::Arch,
	r#type: crate::org::apache::commons::lang3::arch::processor::Type,
}

impl Processor {
	pub fn new(arch: &crate::org::apache::commons::lang3::arch::processor::Arch, r#type: &crate::org::apache::commons::lang3::arch::processor::Type) -> crate::org::apache::commons::lang3::arch::processor::Processor {
		let mut self_ = Processor {
			arch: null,
			r#type: null,
		};

		self_.arch = arch;
		self_.type = r#type;
		self_
	}

	/// Gets the processor architecture as an {@link Arch} enum.
	/// The processor architecture defines, if the processor has
	/// a 32 or 64 bit architecture.
	/// @return A {@link Arch} enum.
	pub fn get_arch(&self) -> crate::org::apache::commons::lang3::arch::processor::Arch {
		return self.arch;
	}

	/// Gets the processor type as {@link Type} enum.
	/// The processor type defines, if the processor is for example
	/// an x86 or PPA.
	/// @return A {@link Type} enum.
	pub fn get_type(&self) -> crate::org::apache::commons::lang3::arch::processor::Type {
		return self.r#type;
	}

	/// Tests if {@link Processor} is 32 bit.
	/// @return {@code true}, if {@link Processor} is {@link Arch#BIT_32}, else {@code false}.
	pub fn is32_bit(&self) -> bool {
		return crate::org::apache::commons::lang3::arch::processor::Arch::Bit32 == self.arch;
	}

	/// Tests if {@link Processor} is 64 bit.
	/// @return {@code true}, if {@link Processor} is {@link Arch#BIT_64}, else {@code false}.
	pub fn is64_bit(&self) -> bool {
		return crate::org::apache::commons::lang3::arch::processor::Arch::Bit64 == self.arch;
	}

	/// Tests if {@link Processor} is type of Aarch64.
	/// @return {@code true}, if {@link Processor} is {@link Type#AARCH_64}, else {@code false}.
	/// @since 3.13.0
	pub fn is_aarch64(&self) -> bool {
		return crate::org::apache::commons::lang3::arch::processor::Type::Aarch64 == self.r#type;
	}

	/// Tests if {@link Processor} is type of Intel Itanium.
	/// @return {@code true}. if {@link Processor} is {@link Type#IA_64}, else {@code false}.
	pub fn is_i_a64(&self) -> bool {
		return crate::org::apache::commons::lang3::arch::processor::Type::Ia64 == self.r#type;
	}

	/// Tests if {@link Processor} is type of Power PC.
	/// @return {@code true}. if {@link Processor} is {@link Type#PPC}, else {@code false}.
	pub fn is_p_p_c(&self) -> bool {
		return crate::org::apache::commons::lang3::arch::processor::Type::Ppc == self.r#type;
	}

	/// Tests if {@link Processor} is type of RISC-V.
	/// @return {@code true}. if {@link Processor} is {@link Type#RISC_V}, else {@code false}.
	/// @since 3.14.0
	pub fn is_r_i_s_c_v(&self) -> bool {
		return crate::org::apache::commons::lang3::arch::processor::Type::RiscV == self.r#type;
	}

	/// Tests if {@link Processor} is type of x86.
	/// @return {@code true}, if {@link Processor} is {@link Type#X86}, else {@code false}.
	pub fn is_x86(&self) -> bool {
		return crate::org::apache::commons::lang3::arch::processor::Type::X86 == self.r#type;
	}

	pub fn to_string(&self) -> java::lang::String {
		/* final */ let builder: StringBuilder = StringBuilder::new();
		builder.append(&self.r#type.get_label()).append(' ').append(&self.arch.get_label());
		return builder.toString();
	}
}

/// The {@link Arch} enum defines the architecture of
/// a microprocessor. The architecture represents the bit value
/// of the microprocessor.
/// The following architectures are defined:
/// <ul>
/// <li>32-bit</li>
/// <li>64-bit</li>
/// <li>Unknown</li>
/// </ul>
pub enum Arch {
	Bit32,
	Bit64,
	Unknown
}

impl Arch {
	pub fn label(self) -> java::lang::String {
		match self {
			Arch::Bit32 => "32-bit",
			Arch::Bit64 => "64-bit",
			Arch::Unknown => "Unknown",
		}
	}

	/// Gets the label suitable for display.
	/// @return the label.
	pub fn get_label(&self) -> java::lang::String {
		return self.label;
	}
}

/// The {@link Type} enum defines types of a microprocessor.
/// The following types are defined:
/// <ul>
/// <li>AArch64</li>
/// <li>x86</li>
/// <li>ia64</li>
/// <li>PPC</li>
/// <li>RISCV</li>
/// <li>Unknown</li>
/// </ul>
pub enum Type {
	Aarch64,
	X86,
	Ia64,
	Ppc,
	RiscV,
	Unknown
}

impl Type {
	pub fn label(self) -> java::lang::String {
		match self {
			Type::Aarch64 => "AArch64",
			Type::X86 => "x86",
			Type::Ia64 => "IA-64",
			Type::Ppc => "PPC",
			Type::RiscV => "RISC-V",
			Type::Unknown => "Unknown",
		}
	}

	/// Gets the label suitable for display.
	/// @return the label.
	/// @since 3.13.0
	pub fn get_label(&self) -> java::lang::String {
		return self.label;
	}
}