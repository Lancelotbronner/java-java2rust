use java::util::UUID;

/// Static methods to convert a type into another, with endianness and bit ordering awareness.
/// <p>
/// The methods names follow a naming rule:<br>
/// {@code <source type>[source endianness][source bit ordering]To<destination type>[destination endianness][destination bit ordering]}
/// </p>
/// <p>
/// Source/destination type fields is one of the following:
/// </p>
/// <ul>
/// <li>binary: an array of booleans</li>
/// <li>byte or byteArray</li>
/// <li>int or intArray</li>
/// <li>long or longArray</li>
/// <li>hex: a String containing hexadecimal digits (lowercase in destination)</li>
/// <li>hexDigit: a {@code char} containing a hexadecimal digit (lowercase in destination)</li>
/// <li>uuid</li>
/// </ul>
/// <p>
/// Endianness field: little-endian is the default, in this case the field is absent. In case of big-endian, the field is "Be".<br>
/// Bit ordering: LSB0 is the default, in this case the field is absent. In case of MSB0, the field is "Msb0" (Camel-case).
/// </p>
/// <p>
/// Example: intBeMsb0ToHex convert an {@code int} with big-endian byte order and MSB0 bit order into its hexadecimal string representation
/// </p>
/// <p>
/// Most of the methods provide only default encoding for destination, this limits the number of ways to do one thing. Unless you are dealing with data from/to
/// outside of the JVM platform, you should not need to use "Be" and "Msb0" methods.
/// </p>
/// <p>
/// Development status: work on going, only a part of the little-endian, LSB0 methods implemented so far.
/// </p>
/// @since 3.2
pub struct Conversion;

impl Conversion {
	/// Converts the first 4 bits of a binary (represented as boolean array) in big-endian MSB0 bit ordering to a hexadecimal digit.
	/// <p>
	/// (1, 0, 0, 0) is converted as follow: '8' (1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0) is converted to '4'.
	/// </p>
	/// @param src the binary to convert.
	/// @return a hexadecimal digit representing the selected bits.
	/// @throws IllegalArgumentException if {@code src} is empty.
	/// @throws NullPointerException     if {@code src} is {@code null}.
	pub fn binary_be_msb0_to_hex_digit(src: &[bool]) -> u16 {
		return crate::org::apache::commons::lang3::conversion::Conversion::binary_be_msb0_to_hex_digit(src, 0)?;
	}

	/// Converts a binary (represented as boolean array) in big-endian MSB0 bit ordering to a hexadecimal digit.
	/// <p>
	/// (1, 0, 0, 0) with srcPos = 0 is converted as follow: '8' (1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0) with srcPos = 2 is converted to '5'.
	/// </p>
	/// @param src    the binary to convert.
	/// @param srcPos the position of the LSB to start the conversion.
	/// @return a hexadecimal digit representing the selected bits.
	/// @throws IllegalArgumentException  if {@code src} is empty.
	/// @throws NullPointerException      if {@code src} is {@code null}.
	/// @throws IndexOutOfBoundsException if {@code srcPos} is outside the array.
	pub fn binary_be_msb0_to_hex_digit(src: &[bool], src_pos: i32) -> u16 {
		// JDK 9: Objects.checkIndex(int index, int length)
		if Integer::compareUnsigned(src_pos, src.length) >= 0 {
			// Throw the correct exception
			if src.length == 0 {
				return Err(IllegalArgumentException::new("Cannot convert an empty array."));
			}
			return Err(IndexOutOfBoundsException::new(src_pos + " is not within array length " + src.length));
		}
		// Little-endian bit 0 position
		/* final */ let pos: i32 = src.length - 1 - src_pos;
		if 3 <= pos && src[pos - 3] {
			if src[pos - 2] {
				if src[pos - 1] {
					return if src[pos] { 'f' } else { 'e' };
				}
				return if src[pos] { 'd' } else { 'c' };
			}
			if src[pos - 1] {
				return if src[pos] { 'b' } else { 'a' };
			}
			return if src[pos] { '9' } else { '8' };
		}
		if 2 <= pos && src[pos - 2] {
			if src[pos - 1] {
				return if src[pos] { '7' } else { '6' };
			}
			return if src[pos] { '5' } else { '4' };
		}
		if 1 <= pos && src[pos - 1] {
			return if src[pos] { '3' } else { '2' };
		}
		return if src[pos] { '1' } else { '0' };
	}

	/// Converts binary (represented as boolean array) into a byte using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the binary to convert.
	/// @param srcPos  the position in {@code src}, in boolean unit, from where to start the conversion.
	/// @param dstInit initial value of the destination byte.
	/// @param dstPos  the position of the LSB, in bits, in the result byte.
	/// @param nBools  the number of booleans to convert.
	/// @return a byte containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools - 1 + dstPos >= 8}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nBools > src.length}.
	pub fn binary_to_byte(src: &[bool], src_pos: i32, dst_init: i8, dst_pos: i32, n_bools: i32) -> i8 {
		if src.length == 0 && src_pos == 0 || 0 == n_bools {
			return dst_init;
		}
		if n_bools - 1 + dst_pos >= Byte::SIZE {
			return Err(IllegalArgumentException::new("nBools - 1 + dstPos >= 8"));
		}
		let mut out: i8 = dst_init;
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + dst_pos;
			/* final */ let bits: i32 = (if src[i + src_pos] { 1 } else { 0 }) << shift;
			/* final */ let mask: i32 = 0x1 << shift;
			out = (out & !mask | bits) as i8;
		}
		return out;
	}

	/// Converts binary (represented as boolean array) to a hexadecimal digit using the default (LSB0) bit ordering.
	/// <p>
	/// (1, 0, 0, 0) is converted as follow: '1'.
	/// </p>
	/// @param src the binary to convert.
	/// @return a hexadecimal digit representing the selected bits.
	/// @throws IllegalArgumentException if {@code src} is empty.
	/// @throws NullPointerException     if {@code src} is {@code null}.
	pub fn binary_to_hex_digit(src: &[bool]) -> u16 {
		return crate::org::apache::commons::lang3::conversion::Conversion::binary_to_hex_digit(src, 0)?;
	}

	/// Converts binary (represented as boolean array) to a hexadecimal digit using the default (LSB0) bit ordering.
	/// <p>
	/// (1, 0, 0, 0) is converted as follow: '1'.
	/// </p>
	/// @param src    the binary to convert.
	/// @param srcPos the position of the LSB to start the conversion.
	/// @return a hexadecimal digit representing the selected bits.
	/// @throws IllegalArgumentException if {@code src} is empty.
	/// @throws NullPointerException     if {@code src} is {@code null}.
	pub fn binary_to_hex_digit(src: &[bool], src_pos: i32) -> u16 {
		if src.length == 0 {
			return Err(IllegalArgumentException::new("Cannot convert an empty array."));
		}
		if src.length > src_pos + 3 && src[src_pos + 3] {
			if src[src_pos + 2] {
				if src[src_pos + 1] {
					return if src[src_pos] { 'f' } else { 'e' };
				}
				return if src[src_pos] { 'd' } else { 'c' };
			}
			if src[src_pos + 1] {
				return if src[src_pos] { 'b' } else { 'a' };
			}
			return if src[src_pos] { '9' } else { '8' };
		}
		if src.length > src_pos + 2 && src[src_pos + 2] {
			if src[src_pos + 1] {
				return if src[src_pos] { '7' } else { '6' };
			}
			return if src[src_pos] { '5' } else { '4' };
		}
		if src.length > src_pos + 1 && src[src_pos + 1] {
			return if src[src_pos] { '3' } else { '2' };
		}
		return if src[src_pos] { '1' } else { '0' };
	}

	/// Converts binary (represented as boolean array) to a hexadecimal digit using the MSB0 bit ordering.
	/// <p>
	/// (1, 0, 0, 0) is converted as follow: '8'.
	/// </p>
	/// @param src the binary to convert.
	/// @return a hexadecimal digit representing the selected bits.
	/// @throws IllegalArgumentException if {@code src} is empty, {@code src.length < 4} or {@code src.length > 8}.
	/// @throws NullPointerException     if {@code src} is {@code null}.
	pub fn binary_to_hex_digit_msb0_4bits(src: &[bool]) -> u16 {
		return crate::org::apache::commons::lang3::conversion::Conversion::binary_to_hex_digit_msb0_4bits(src, 0)?;
	}

	/// Converts binary (represented as boolean array) to a hexadecimal digit using the MSB0 bit ordering.
	/// <p>
	/// (1, 0, 0, 0) is converted as follow: '8' (1, 0, 0, 1, 1, 0, 1, 0) with srcPos = 3 is converted to 'D'
	/// </p>
	/// @param src    the binary to convert.
	/// @param srcPos the position of the LSB to start the conversion.
	/// @return a hexadecimal digit representing the selected bits.
	/// @throws IllegalArgumentException if {@code src} is empty, {@code src.length > 8} or {@code src.length - srcPos < 4}.
	/// @throws NullPointerException     if {@code src} is {@code null}.
	pub fn binary_to_hex_digit_msb0_4bits(src: &[bool], src_pos: i32) -> u16 {
		if src.length > Byte::SIZE {
			return Err(IllegalArgumentException::new("src.length > 8: src.length=" + src.length));
		}
		if src.length - src_pos < 4 {
			return Err(IllegalArgumentException::new("src.length - srcPos < 4: src.length=" + src.length + ", srcPos=" + src_pos));
		}
		if src[src_pos + 3] {
			if src[src_pos + 2] {
				if src[src_pos + 1] {
					return if src[src_pos] { 'f' } else { '7' };
				}
				return if src[src_pos] { 'b' } else { '3' };
			}
			if src[src_pos + 1] {
				return if src[src_pos] { 'd' } else { '5' };
			}
			return if src[src_pos] { '9' } else { '1' };
		}
		if src[src_pos + 2] {
			if src[src_pos + 1] {
				return if src[src_pos] { 'e' } else { '6' };
			}
			return if src[src_pos] { 'a' } else { '2' };
		}
		if src[src_pos + 1] {
			return if src[src_pos] { 'c' } else { '4' };
		}
		return if src[src_pos] { '8' } else { '0' };
	}

	/// Converts binary (represented as boolean array) into an int using the default (little endian, LSB0) byte and bit ordering.
	/// @param src     the binary to convert.
	/// @param srcPos  the position in {@code src}, in boolean unit, from where to start the conversion.
	/// @param dstInit initial value of the destination int.
	/// @param dstPos  the position of the LSB, in bits, in the result int.
	/// @param nBools  the number of booleans to convert.
	/// @return an int containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools - 1 + dstPos >= 32}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nBools > src.length}.
	pub fn binary_to_int(src: &[bool], src_pos: i32, dst_init: i32, dst_pos: i32, n_bools: i32) -> i32 {
		if src.length == 0 && src_pos == 0 || 0 == n_bools {
			return dst_init;
		}
		if n_bools - 1 + dst_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("nBools - 1 + dstPos >= 32"));
		}
		let mut out: i32 = dst_init;
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + dst_pos;
			/* final */ let bits: i32 = (if src[i + src_pos] { 1 } else { 0 }) << shift;
			/* final */ let mask: i32 = 0x1 << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts binary (represented as boolean array) into a long using the default (little endian, LSB0) byte and bit ordering.
	/// @param src     the binary to convert.
	/// @param srcPos  the position in {@code src}, in boolean unit, from where to start the conversion.
	/// @param dstInit initial value of the destination long.
	/// @param dstPos  the position of the LSB, in bits, in the result long.
	/// @param nBools  the number of booleans to convert.
	/// @return a long containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools - 1 + dstPos >= 64}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nBools > src.length}.
	pub fn binary_to_long(src: &[bool], src_pos: i32, dst_init: i64, dst_pos: i32, n_bools: i32) -> i64 {
		if src.length == 0 && src_pos == 0 || 0 == n_bools {
			return dst_init;
		}
		if n_bools - 1 + dst_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("nBools - 1 + dstPos >= 64"));
		}
		let mut out: i64 = dst_init;
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + dst_pos;
			/* final */ let bits: i64 = (if src[i + src_pos] { 1 } else { 0 }) << shift;
			/* final */ let mask: i64 = 0x1 << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts binary (represented as boolean array) into a short using the default (little endian, LSB0) byte and bit ordering.
	/// @param src     the binary to convert.
	/// @param srcPos  the position in {@code src}, in boolean unit, from where to start the conversion.
	/// @param dstInit initial value of the destination short.
	/// @param dstPos  the position of the LSB, in bits, in the result short.
	/// @param nBools  the number of booleans to convert.
	/// @return a short containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools - 1 + dstPos >= 16}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nBools > src.length}.
	pub fn binary_to_short(src: &[bool], src_pos: i32, dst_init: i16, dst_pos: i32, n_bools: i32) -> i16 {
		if src.length == 0 && src_pos == 0 || 0 == n_bools {
			return dst_init;
		}
		if n_bools - 1 + dst_pos >= Short::SIZE {
			return Err(IllegalArgumentException::new("nBools - 1 + dstPos >= 16"));
		}
		let mut out: i16 = dst_init;
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + dst_pos;
			/* final */ let bits: i32 = (if src[i + src_pos] { 1 } else { 0 }) << shift;
			/* final */ let mask: i32 = 0x1 << shift;
			out = (out & !mask | bits) as i16;
		}
		return out;
	}

	/// Converts an array of byte into an int using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the byte array to convert.
	/// @param srcPos  the position in {@code src}, in byte unit, from where to start the conversion.
	/// @param dstInit initial value of the destination int.
	/// @param dstPos  the position of the LSB, in bits, in the result int.
	/// @param nBytes  the number of bytes to convert.
	/// @return an int containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nBytes - 1) * 8 + dstPos >= 32}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nBytes > src.length}.
	pub fn byte_array_to_int(src: &[i8], src_pos: i32, dst_init: i32, dst_pos: i32, n_bytes: i32) -> i32 {
		if src.length == 0 && src_pos == 0 || 0 == n_bytes {
			return dst_init;
		}
		if (n_bytes - 1) * Byte::SIZE + dst_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("(nBytes - 1) * 8 + dstPos >= 32"));
		}
		let mut out: i32 = dst_init;
		for i in 0..n_bytes {
			/* final */ let shift: i32 = i * Byte::SIZE + dst_pos;
			/* final */ let bits: i32 = (0xff & src[i + src_pos]) << shift;
			/* final */ let mask: i32 = 0xff << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts an array of byte into a long using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the byte array to convert.
	/// @param srcPos  the position in {@code src}, in byte unit, from where to start the conversion.
	/// @param dstInit initial value of the destination long.
	/// @param dstPos  the position of the LSB, in bits, in the result long.
	/// @param nBytes  the number of bytes to convert.
	/// @return a long containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nBytes - 1) * 8 + dstPos >= 64}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nBytes > src.length}.
	pub fn byte_array_to_long(src: &[i8], src_pos: i32, dst_init: i64, dst_pos: i32, n_bytes: i32) -> i64 {
		if src.length == 0 && src_pos == 0 || 0 == n_bytes {
			return dst_init;
		}
		if (n_bytes - 1) * Byte::SIZE + dst_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nBytes - 1) * 8 + dstPos >= 64"));
		}
		let mut out: i64 = dst_init;
		for i in 0..n_bytes {
			/* final */ let shift: i32 = i * Byte::SIZE + dst_pos;
			/* final */ let bits: i64 = (0xff & src[i + src_pos]) << shift;
			/* final */ let mask: i64 = 0xff << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts an array of byte into a short using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the byte array to convert.
	/// @param srcPos  the position in {@code src}, in byte unit, from where to start the conversion.
	/// @param dstInit initial value of the destination short.
	/// @param dstPos  the position of the LSB, in bits, in the result short.
	/// @param nBytes  the number of bytes to convert.
	/// @return a short containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nBytes - 1) * 8 + dstPos >= 16}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nBytes > src.length}.
	pub fn byte_array_to_short(src: &[i8], src_pos: i32, dst_init: i16, dst_pos: i32, n_bytes: i32) -> i16 {
		if src.length == 0 && src_pos == 0 || 0 == n_bytes {
			return dst_init;
		}
		if (n_bytes - 1) * Byte::SIZE + dst_pos >= Short::SIZE {
			return Err(IllegalArgumentException::new("(nBytes - 1) * 8 + dstPos >= 16"));
		}
		let mut out: i16 = dst_init;
		for i in 0..n_bytes {
			/* final */ let shift: i32 = i * Byte::SIZE + dst_pos;
			/* final */ let bits: i32 = (0xff & src[i + src_pos]) << shift;
			/* final */ let mask: i32 = 0xff << shift;
			out = (out & !mask | bits) as i16;
		}
		return out;
	}

	/// Converts bytes from an array into a UUID using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the byte array to convert.
	/// @param srcPos the position in {@code src} where to copy the result from.
	/// @return a UUID.
	/// @throws NullPointerException     if {@code src} is {@code null}.
	/// @throws IllegalArgumentException if array does not contain at least 16 bytes beginning with {@code srcPos}.
	pub fn byte_array_to_uuid(src: &[i8], src_pos: i32) -> java::util::UUID {
		if src.length - src_pos < 16 {
			return Err(IllegalArgumentException::new("Need at least 16 bytes for UUID"));
		}
		return UUID::new(&crate::org::apache::commons::lang3::conversion::Conversion::byte_array_to_long(src, src_pos, 0, 0, Byte::SIZE)?, &crate::org::apache::commons::lang3::conversion::Conversion::byte_array_to_long(src, src_pos + 8, 0, 0, Byte::SIZE)?);
	}

	/// Converts a byte into an array of boolean using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the byte to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBools the number of booleans to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools -  1 + srcPos >= 8}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBools > dst.length}.
	pub fn byte_to_binary(src: i8, src_pos: i32, dst: &mut [bool], mut dst_pos: i32, n_bools: i32) -> &[bool] {
		if 0 == n_bools {
			return dst;
		}
		if n_bools - 1 + src_pos >= Byte::SIZE {
			return Err(IllegalArgumentException::new("nBools -  1 + srcPos >= 8"));
		}
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + src_pos;
			dst[dst_pos + i] = (0x1 & src /* signed */ >> shift) != 0;
		}
		return dst;
	}

	/// Converts a byte into an array of char using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the byte to convert.
	/// @param srcPos  the position in {@code src}, in bits, from where to start the conversion.
	/// @param dstInit the initial value for the result String.
	/// @param dstPos  the position in {@code dst} where to copy the result.
	/// @param nHexs   the number of chars to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws IllegalArgumentException        if {@code (nHexs - 1) * 4 + srcPos >= 8}.
	/// @throws StringIndexOutOfBoundsException if {@code dst.init.length() < dstPos}.
	pub fn byte_to_hex(src: i8, src_pos: i32, dst_init: &java::lang::String, dst_pos: i32, n_hexs: i32) -> java::lang::String {
		if 0 == n_hexs {
			return dst_init;
		}
		if (n_hexs - 1) * 4 + src_pos >= Byte::SIZE {
			return Err(IllegalArgumentException::new("(nHexs - 1) * 4 + srcPos >= 8"));
		}
		/* final */ let sb: StringBuilder = StringBuilder::new(dst_init);
		let mut append: i32 = sb.length();
		for i in 0..n_hexs {
			/* final */ let shift: i32 = i * 4 + src_pos;
			/* final */ let bits: i32 = 0xF & src /* signed */ >> shift;
			if dst_pos + i == append {
				append += 1;
				sb.append(&crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			} else {
				sb.setCharAt(dst_pos + i, &crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			}
		}
		return sb.toString();
	}

	/// Converts a hexadecimal digit into binary (represented as boolean array) using the MSB0 bit ordering.
	/// <p>
	/// '1' is converted as follow: (0, 0, 0, 1).
	/// </p>
	/// @param hexChar the hexadecimal digit to convert.
	/// @return a boolean array with the binary representation of {@code hexDigit}.
	/// @throws IllegalArgumentException if {@code hexDigit} is not a hexadecimal digit.
	pub fn hex_digit_msb0_to_binary(hex_char: u16) -> &[bool] {
		match hex_char {
			'0' => crate::org::apache::commons::lang3::conversion::FFFF.clone(),
			'1' => crate::org::apache::commons::lang3::conversion::FFFT.clone(),
			'2' => crate::org::apache::commons::lang3::conversion::FFTF.clone(),
			'3' => crate::org::apache::commons::lang3::conversion::FFTT.clone(),
			'4' => crate::org::apache::commons::lang3::conversion::FTFF.clone(),
			'5' => crate::org::apache::commons::lang3::conversion::FTFT.clone(),
			'6' => crate::org::apache::commons::lang3::conversion::FTTF.clone(),
			'7' => crate::org::apache::commons::lang3::conversion::FTTT.clone(),
			'8' => crate::org::apache::commons::lang3::conversion::TFFF.clone(),
			'9' => crate::org::apache::commons::lang3::conversion::TFFT.clone(),
			// fall through
			'a' => {
			},
			'A' => crate::org::apache::commons::lang3::conversion::TFTF.clone(),
			// fall through
			'b' => {
			},
			'B' => crate::org::apache::commons::lang3::conversion::TFTT.clone(),
			// fall through
			'c' => {
			},
			'C' => crate::org::apache::commons::lang3::conversion::TTFF.clone(),
			// fall through
			'd' => {
			},
			'D' => crate::org::apache::commons::lang3::conversion::TTFT.clone(),
			// fall through
			'e' => {
			},
			'E' => crate::org::apache::commons::lang3::conversion::TTTF.clone(),
			// fall through
			'f' => {
			},
			'F' => crate::org::apache::commons::lang3::conversion::TTTT.clone(),
			_ => {
				return Err(IllegalArgumentException::new("Cannot convert '" + hex_char + "' to a hexadecimal digit"));
			}
		}
	}

	/// Converts a hexadecimal digit into an int using the MSB0 bit ordering.
	/// <p>
	/// '1' is converted to 8.
	/// </p>
	/// @param hexChar the hexadecimal digit to convert.
	/// @return an int equals to {@code hexDigit}.
	/// @throws IllegalArgumentException if {@code hexDigit} is not a hexadecimal digit.
	pub fn hex_digit_msb0_to_int(hex_char: u16) -> i32 {
		match hex_char {
			'0' => 0x0,
			'1' => 0x8,
			'2' => 0x4,
			'3' => 0xC,
			'4' => 0x2,
			'5' => 0xA,
			'6' => 0x6,
			'7' => 0xE,
			'8' => 0x1,
			'9' => 0x9,
			// fall through
			'a' => {
			},
			'A' => 0x5,
			// fall through
			'b' => {
			},
			'B' => 0xD,
			// fall through
			'c' => {
			},
			'C' => 0x3,
			// fall through
			'd' => {
			},
			'D' => 0xB,
			// fall through
			'e' => {
			},
			'E' => 0x7,
			// fall through
			'f' => {
			},
			'F' => 0xF,
			_ => {
				return Err(IllegalArgumentException::new("Cannot convert '" + hex_char + "' to a hexadecimal digit"));
			}
		}
	}

	/// Converts a hexadecimal digit into binary (represented as boolean array) using the default (LSB0) bit ordering.
	/// <p>
	/// '1' is converted as follow: (1, 0, 0, 0).
	/// </p>
	/// @param hexChar the hexadecimal digit to convert.
	/// @return a boolean array with the binary representation of {@code hexDigit}.
	/// @throws IllegalArgumentException if {@code hexDigit} is not a hexadecimal digit.
	pub fn hex_digit_to_binary(hex_char: u16) -> &[bool] {
		match hex_char {
			'0' => crate::org::apache::commons::lang3::conversion::FFFF.clone(),
			'1' => crate::org::apache::commons::lang3::conversion::TFFF.clone(),
			'2' => crate::org::apache::commons::lang3::conversion::FTFF.clone(),
			'3' => crate::org::apache::commons::lang3::conversion::TTFF.clone(),
			'4' => crate::org::apache::commons::lang3::conversion::FFTF.clone(),
			'5' => crate::org::apache::commons::lang3::conversion::TFTF.clone(),
			'6' => crate::org::apache::commons::lang3::conversion::FTTF.clone(),
			'7' => crate::org::apache::commons::lang3::conversion::TTTF.clone(),
			'8' => crate::org::apache::commons::lang3::conversion::FFFT.clone(),
			'9' => crate::org::apache::commons::lang3::conversion::TFFT.clone(),
			// fall through
			'a' => {
			},
			'A' => crate::org::apache::commons::lang3::conversion::FTFT.clone(),
			// fall through
			'b' => {
			},
			'B' => crate::org::apache::commons::lang3::conversion::TTFT.clone(),
			// fall through
			'c' => {
			},
			'C' => crate::org::apache::commons::lang3::conversion::FFTT.clone(),
			// fall through
			'd' => {
			},
			'D' => crate::org::apache::commons::lang3::conversion::TFTT.clone(),
			// fall through
			'e' => {
			},
			'E' => crate::org::apache::commons::lang3::conversion::FTTT.clone(),
			// fall through
			'f' => {
			},
			'F' => crate::org::apache::commons::lang3::conversion::TTTT.clone(),
			_ => {
				return Err(IllegalArgumentException::new("Cannot convert '" + hex_char + "' to a hexadecimal digit"));
			}
		}
	}

	/// Converts a hexadecimal digit into an int using the default (LSB0) bit ordering.
	/// <p>
	/// '1' is converted to 1
	/// </p>
	/// @param hexChar the hexadecimal digit to convert.
	/// @return an int equals to {@code hexDigit}.
	/// @throws IllegalArgumentException if {@code hexDigit} is not a hexadecimal digit.
	pub fn hex_digit_to_int(hex_char: u16) -> i32 {
		/* final */ let digit: i32 = Character::digit(hex_char, 16);
		if digit < 0 {
			return Err(IllegalArgumentException::new("Cannot convert '" + hex_char + "' to a hexadecimal digit"));
		}
		return digit;
	}

	/// Converts a hexadecimal string into a byte using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the hexadecimal string to convert.
	/// @param srcPos  the position in {@code src}, in char unit, from where to start the conversion.
	/// @param dstInit initial value of the destination byte.
	/// @param dstPos  the position of the LSB, in bits, in the result byte.
	/// @param nHex    the number of Chars to convert.
	/// @return a byte containing the selected bits.
	/// @throws IllegalArgumentException if {@code (nHex-1)*4+dstPos >= 8}.
	pub fn hex_to_byte(src: &java::lang::String, src_pos: i32, dst_init: i8, dst_pos: i32, n_hex: i32) -> i8 {
		if 0 == n_hex {
			return dst_init;
		}
		if (n_hex - 1) * 4 + dst_pos >= Byte::SIZE {
			return Err(IllegalArgumentException::new("(nHex - 1) * 4 + dstPos >= 8"));
		}
		let mut out: i8 = dst_init;
		for i in 0..n_hex {
			/* final */ let shift: i32 = i * 4 + dst_pos;
			/* final */ let bits: i32 = (0xf & crate::org::apache::commons::lang3::conversion::Conversion::hex_digit_to_int(&src.charAt(i + src_pos))?) << shift;
			/* final */ let mask: i32 = 0xf << shift;
			out = (out & !mask | bits) as i8;
		}
		return out;
	}

	/// Converts an array of char into an int using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the hexadecimal string to convert.
	/// @param srcPos  the position in {@code src}, in char unit, from where to start the conversion.
	/// @param dstInit initial value of the destination int.
	/// @param dstPos  the position of the LSB, in bits, in the result int.
	/// @param nHex    the number of chars to convert.
	/// @return an int containing the selected bits.
	/// @throws IllegalArgumentException if {@code (nHexs - 1) * 4 + dstPos >= 32}.
	pub fn hex_to_int(src: &java::lang::String, src_pos: i32, dst_init: i32, dst_pos: i32, n_hex: i32) -> i32 {
		if 0 == n_hex {
			return dst_init;
		}
		if (n_hex - 1) * 4 + dst_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("(nHexs - 1) * 4 + dstPos >= 32"));
		}
		let mut out: i32 = dst_init;
		for i in 0..n_hex {
			/* final */ let shift: i32 = i * 4 + dst_pos;
			/* final */ let bits: i32 = (0xf & crate::org::apache::commons::lang3::conversion::Conversion::hex_digit_to_int(&src.charAt(i + src_pos))?) << shift;
			/* final */ let mask: i32 = 0xf << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts an array of char into a long using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the hexadecimal string to convert.
	/// @param srcPos  the position in {@code src}, in char unit, from where to start the conversion.
	/// @param dstInit initial value of the destination long.
	/// @param dstPos  the position of the LSB, in bits, in the result long.
	/// @param nHex    the number of chars to convert.
	/// @return a long containing the selected bits.
	/// @throws IllegalArgumentException if {@code (nHexs - 1) * 4 + dstPos >= 64}.
	pub fn hex_to_long(src: &java::lang::String, src_pos: i32, dst_init: i64, dst_pos: i32, n_hex: i32) -> i64 {
		if 0 == n_hex {
			return dst_init;
		}
		if (n_hex - 1) * 4 + dst_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nHexs - 1) * 4 + dstPos >= 64"));
		}
		let mut out: i64 = dst_init;
		for i in 0..n_hex {
			/* final */ let shift: i32 = i * 4 + dst_pos;
			/* final */ let bits: i64 = (0xf & crate::org::apache::commons::lang3::conversion::Conversion::hex_digit_to_int(&src.charAt(i + src_pos))?) << shift;
			/* final */ let mask: i64 = 0xf << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts an array of char into a short using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the hexadecimal string to convert.
	/// @param srcPos  the position in {@code src}, in char unit, from where to start the conversion.
	/// @param dstInit initial value of the destination short.
	/// @param dstPos  the position of the LSB, in bits, in the result short.
	/// @param nHex    the number of chars to convert.
	/// @return a short containing the selected bits.
	/// @throws IllegalArgumentException if {@code (nHexs - 1) * 4 + dstPos >= 16}.
	pub fn hex_to_short(src: &java::lang::String, src_pos: i32, dst_init: i16, dst_pos: i32, n_hex: i32) -> i16 {
		if 0 == n_hex {
			return dst_init;
		}
		if (n_hex - 1) * 4 + dst_pos >= Short::SIZE {
			return Err(IllegalArgumentException::new("(nHexs - 1) * 4 + dstPos >= 16"));
		}
		let mut out: i16 = dst_init;
		for i in 0..n_hex {
			/* final */ let shift: i32 = i * 4 + dst_pos;
			/* final */ let bits: i32 = (0xf & crate::org::apache::commons::lang3::conversion::Conversion::hex_digit_to_int(&src.charAt(i + src_pos))?) << shift;
			/* final */ let mask: i32 = 0xf << shift;
			out = (out & !mask | bits) as i16;
		}
		return out;
	}

	/// Converts an array of int into a long using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the int array to convert.
	/// @param srcPos  the position in {@code src}, in int unit, from where to start the conversion.
	/// @param dstInit initial value of the destination long.
	/// @param dstPos  the position of the LSB, in bits, in the result long.
	/// @param nInts   the number of ints to convert.
	/// @return a long containing the selected bits.
	/// @throws IllegalArgumentException       if {@code (nInts - 1) * 32 + dstPos >= 64}.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nInts > src.length}.
	pub fn int_array_to_long(src: &[i32], src_pos: i32, dst_init: i64, dst_pos: i32, n_ints: i32) -> i64 {
		if src.length == 0 && src_pos == 0 || 0 == n_ints {
			return dst_init;
		}
		if (n_ints - 1) * Integer::SIZE + dst_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nInts - 1) * 32 + dstPos >= 64"));
		}
		let mut out: i64 = dst_init;
		for i in 0..n_ints {
			/* final */ let shift: i32 = i * Integer::SIZE + dst_pos;
			/* final */ let bits: i64 = (0xffffffff & src[i + src_pos]) << shift;
			/* final */ let mask: i64 = 0xffffffff << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts an int into an array of boolean using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the int to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBools the number of booleans to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools -  1 + srcPos >= 32}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBools > dst.length}.
	pub fn int_to_binary(src: i32, src_pos: i32, dst: &mut [bool], mut dst_pos: i32, n_bools: i32) -> &[bool] {
		if 0 == n_bools {
			return dst;
		}
		if n_bools - 1 + src_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("nBools -  1 + srcPos >= 32"));
		}
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + src_pos;
			dst[dst_pos + i] = (0x1 & src /* signed */ >> shift) != 0;
		}
		return dst;
	}

	/// Converts an int into an array of byte using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the int to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBytes the number of bytes to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nBytes - 1) * 8 + srcPos >= 32}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBytes > dst.length}.
	pub fn int_to_byte_array(src: i32, src_pos: i32, dst: &mut [i8], mut dst_pos: i32, n_bytes: i32) -> &[i8] {
		if 0 == n_bytes {
			return dst;
		}
		if (n_bytes - 1) * Byte::SIZE + src_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("(nBytes - 1) * 8 + srcPos >= 32"));
		}
		for i in 0..n_bytes {
			/* final */ let shift: i32 = i * Byte::SIZE + src_pos;
			dst[dst_pos + i] = (0xff & src /* signed */ >> shift) as i8;
		}
		return dst;
	}

	/// Converts an int into an array of char using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the int to convert.
	/// @param srcPos  the position in {@code src}, in bits, from where to start the conversion.
	/// @param dstInit the initial value for the result String.
	/// @param dstPos  the position in {@code dst} where to copy the result.
	/// @param nHexs   the number of chars to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws IllegalArgumentException        if {@code (nHexs - 1) * 4 + srcPos >= 32}.
	/// @throws StringIndexOutOfBoundsException if {@code dst.init.length() < dstPos}.
	pub fn int_to_hex(src: i32, src_pos: i32, dst_init: &java::lang::String, dst_pos: i32, n_hexs: i32) -> java::lang::String {
		if 0 == n_hexs {
			return dst_init;
		}
		if (n_hexs - 1) * 4 + src_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("(nHexs - 1) * 4 + srcPos >= 32"));
		}
		/* final */ let sb: StringBuilder = StringBuilder::new(dst_init);
		let mut append: i32 = sb.length();
		for i in 0..n_hexs {
			/* final */ let shift: i32 = i * 4 + src_pos;
			/* final */ let bits: i32 = 0xF & src /* signed */ >> shift;
			if dst_pos + i == append {
				append += 1;
				sb.append(&crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			} else {
				sb.setCharAt(dst_pos + i, &crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			}
		}
		return sb.toString();
	}

	/// Converts the 4 LSB of an int to a hexadecimal digit.
	/// <p>
	/// 0 returns '0'
	/// </p>
	/// <p>
	/// 1 returns '1'
	/// </p>
	/// <p>
	/// 10 returns 'A' and so on...
	/// </p>
	/// @param nibble the 4 bits to convert.
	/// @return a hexadecimal digit representing the 4 LSB of {@code nibble}.
	/// @throws IllegalArgumentException if {@code nibble < 0} or {@code nibble > 15}.
	pub fn int_to_hex_digit(nibble: i32) -> u16 {
		/* final */ let c: char = Character::forDigit(nibble, 16);
		if c == Character::MIN_VALUE {
			return Err(IllegalArgumentException::new("nibble value not between 0 and 15: " + nibble));
		}
		return c;
	}

	/// Converts the 4 LSB of an int to a hexadecimal digit encoded using the MSB0 bit ordering.
	/// <p>
	/// 0 returns '0'
	/// </p>
	/// <p>
	/// 1 returns '8'
	/// </p>
	/// <p>
	/// 10 returns '5' and so on...
	/// </p>
	/// @param nibble the 4 bits to convert.
	/// @return a hexadecimal digit representing the 4 LSB of {@code nibble}.
	/// @throws IllegalArgumentException if {@code nibble < 0} or {@code nibble > 15}.
	pub fn int_to_hex_digit_msb0(nibble: i32) -> u16 {
		match nibble {
			0x0 => '0',
			0x1 => '8',
			0x2 => '4',
			0x3 => 'c',
			0x4 => '2',
			0x5 => 'a',
			0x6 => '6',
			0x7 => 'e',
			0x8 => '1',
			0x9 => '9',
			0xA => '5',
			0xB => 'd',
			0xC => '3',
			0xD => 'b',
			0xE => '7',
			0xF => 'f',
			_ => {
				return Err(IllegalArgumentException::new("nibble value not between 0 and 15: " + nibble));
			}
		}
	}

	/// Converts an int into an array of short using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the int to convert.
	/// @param srcPos  the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst     the destination array.
	/// @param dstPos  the position in {@code dst} where to copy the result.
	/// @param nShorts the number of shorts to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nShorts - 1) * 16 + srcPos >= 32}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nShorts > dst.length}.
	pub fn int_to_short_array(src: i32, src_pos: i32, dst: &mut [i16], mut dst_pos: i32, n_shorts: i32) -> &[i16] {
		if 0 == n_shorts {
			return dst;
		}
		if (n_shorts - 1) * Short::SIZE + src_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("(nShorts - 1) * 16 + srcPos >= 32"));
		}
		for i in 0..n_shorts {
			/* final */ let shift: i32 = i * Short::SIZE + src_pos;
			dst[dst_pos + i] = (0xffff & src /* signed */ >> shift) as i16;
		}
		return dst;
	}

	/// Converts a long into an array of boolean using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the long to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBools the number of booleans to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools -  1 + srcPos >= 64}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBools > dst.length}.
	pub fn long_to_binary(src: i64, src_pos: i32, dst: &mut [bool], mut dst_pos: i32, n_bools: i32) -> &[bool] {
		if 0 == n_bools {
			return dst;
		}
		if n_bools - 1 + src_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("nBools -  1 + srcPos >= 64"));
		}
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + src_pos;
			dst[dst_pos + i] = (0x1 & src /* signed */ >> shift) != 0;
		}
		return dst;
	}

	/// Converts a long into an array of byte using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the long to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBytes the number of bytes to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nBytes - 1) * 8 + srcPos >= 64}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBytes > dst.length}.
	pub fn long_to_byte_array(src: i64, src_pos: i32, dst: &mut [i8], mut dst_pos: i32, n_bytes: i32) -> &[i8] {
		if 0 == n_bytes {
			return dst;
		}
		if (n_bytes - 1) * Byte::SIZE + src_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nBytes - 1) * 8 + srcPos >= 64"));
		}
		for i in 0..n_bytes {
			/* final */ let shift: i32 = i * Byte::SIZE + src_pos;
			dst[dst_pos + i] = (0xff & src /* signed */ >> shift) as i8;
		}
		return dst;
	}

	/// Converts a long into an array of char using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the long to convert.
	/// @param srcPos  the position in {@code src}, in bits, from where to start the conversion.
	/// @param dstInit the initial value for the result String.
	/// @param dstPos  the position in {@code dst} where to copy the result.
	/// @param nHexs   the number of chars to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws IllegalArgumentException        if {@code (nHexs - 1) * 4 + srcPos >= 64}.
	/// @throws StringIndexOutOfBoundsException if {@code dst.init.length() < dstPos}.
	pub fn long_to_hex(src: i64, src_pos: i32, dst_init: &java::lang::String, dst_pos: i32, n_hexs: i32) -> java::lang::String {
		if 0 == n_hexs {
			return dst_init;
		}
		if (n_hexs - 1) * 4 + src_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nHexs - 1) * 4 + srcPos >= 64"));
		}
		/* final */ let sb: StringBuilder = StringBuilder::new(dst_init);
		let mut append: i32 = sb.length();
		for i in 0..n_hexs {
			/* final */ let shift: i32 = i * 4 + src_pos;
			/* final */ let bits: i32 = (0xF & src /* signed */ >> shift) as i32;
			if dst_pos + i == append {
				append += 1;
				sb.append(&crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			} else {
				sb.setCharAt(dst_pos + i, &crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			}
		}
		return sb.toString();
	}

	/// Converts a long into an array of int using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the long to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nInts  the number of ints to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null} and {@code nInts > 0}.
	/// @throws IllegalArgumentException       if {@code (nInts - 1) * 32 + srcPos >= 64}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nInts > dst.length}.
	pub fn long_to_int_array(src: i64, src_pos: i32, dst: &mut [i32], mut dst_pos: i32, n_ints: i32) -> &[i32] {
		if 0 == n_ints {
			return dst;
		}
		if (n_ints - 1) * Integer::SIZE + src_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nInts - 1) * 32 + srcPos >= 64"));
		}
		for i in 0..n_ints {
			/* final */ let shift: i32 = i * Integer::SIZE + src_pos;
			dst[dst_pos + i] = (0xffffffff & src /* signed */ >> shift) as i32;
		}
		return dst;
	}

	/// Converts a long into an array of short using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the long to convert.
	/// @param srcPos  the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst     the destination array.
	/// @param dstPos  the position in {@code dst} where to copy the result.
	/// @param nShorts the number of shorts to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nShorts - 1) * 16 + srcPos >= 64}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nShorts > dst.length}.
	pub fn long_to_short_array(src: i64, src_pos: i32, dst: &mut [i16], mut dst_pos: i32, n_shorts: i32) -> &[i16] {
		if 0 == n_shorts {
			return dst;
		}
		if (n_shorts - 1) * Short::SIZE + src_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nShorts - 1) * 16 + srcPos >= 64"));
		}
		for i in 0..n_shorts {
			/* final */ let shift: i32 = i * Short::SIZE + src_pos;
			dst[dst_pos + i] = (0xffff & src /* signed */ >> shift) as i16;
		}
		return dst;
	}

	/// Converts an array of short into an int using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the short array to convert.
	/// @param srcPos  the position in {@code src}, in short unit, from where to start the conversion.
	/// @param dstInit initial value of the destination int.
	/// @param dstPos  the position of the LSB, in bits, in the result int.
	/// @param nShorts the number of shorts to convert.
	/// @return an int containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nShorts - 1) * 16 + dstPos >= 32}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nShorts > src.length}.
	pub fn short_array_to_int(src: &[i16], src_pos: i32, dst_init: i32, dst_pos: i32, n_shorts: i32) -> i32 {
		if src.length == 0 && src_pos == 0 || 0 == n_shorts {
			return dst_init;
		}
		if (n_shorts - 1) * Short::SIZE + dst_pos >= Integer::SIZE {
			return Err(IllegalArgumentException::new("(nShorts - 1) * 16 + dstPos >= 32"));
		}
		let mut out: i32 = dst_init;
		for i in 0..n_shorts {
			/* final */ let shift: i32 = i * Short::SIZE + dst_pos;
			/* final */ let bits: i32 = (0xffff & src[i + src_pos]) << shift;
			/* final */ let mask: i32 = 0xffff << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts an array of short into a long using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the short array to convert.
	/// @param srcPos  the position in {@code src}, in short unit, from where to start the conversion.
	/// @param dstInit initial value of the destination long.
	/// @param dstPos  the position of the LSB, in bits, in the result long.
	/// @param nShorts the number of shorts to convert.
	/// @return a long containing the selected bits.
	/// @throws NullPointerException           if {@code src} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nShorts - 1) * 16 + dstPos >= 64}.
	/// @throws ArrayIndexOutOfBoundsException if {@code srcPos + nShorts > src.length}.
	pub fn short_array_to_long(src: &[i16], src_pos: i32, dst_init: i64, dst_pos: i32, n_shorts: i32) -> i64 {
		if src.length == 0 && src_pos == 0 || 0 == n_shorts {
			return dst_init;
		}
		if (n_shorts - 1) * Short::SIZE + dst_pos >= Long::SIZE {
			return Err(IllegalArgumentException::new("(nShorts - 1) * 16 + dstPos >= 64"));
		}
		let mut out: i64 = dst_init;
		for i in 0..n_shorts {
			/* final */ let shift: i32 = i * Short::SIZE + dst_pos;
			/* final */ let bits: i64 = (0xffff & src[i + src_pos]) << shift;
			/* final */ let mask: i64 = 0xffff << shift;
			out = out & !mask | bits;
		}
		return out;
	}

	/// Converts a short into an array of boolean using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the short to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBools the number of booleans to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBools -  1 + srcPos >= 16}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBools > dst.length}.
	pub fn short_to_binary(src: i16, src_pos: i32, dst: &mut [bool], mut dst_pos: i32, n_bools: i32) -> &[bool] {
		if 0 == n_bools {
			return dst;
		}
		if n_bools - 1 + src_pos >= Short::SIZE {
			return Err(IllegalArgumentException::new("nBools -  1 + srcPos >= 16"));
		}
		assert!(n_bools - 1 < Short::SIZE - src_pos);
		for i in 0..n_bools {
			/* final */ let shift: i32 = i + src_pos;
			dst[dst_pos + i] = (0x1 & src /* signed */ >> shift) != 0;
		}
		return dst;
	}

	/// Converts a short into an array of byte using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the short to convert.
	/// @param srcPos the position in {@code src}, in bits, from where to start the conversion.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBytes the number of bytes to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code (nBytes - 1) * 8 + srcPos >= 16}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBytes > dst.length}.
	pub fn short_to_byte_array(src: i16, src_pos: i32, dst: &mut [i8], mut dst_pos: i32, n_bytes: i32) -> &[i8] {
		if 0 == n_bytes {
			return dst;
		}
		if (n_bytes - 1) * Byte::SIZE + src_pos >= Short::SIZE {
			return Err(IllegalArgumentException::new("(nBytes - 1) * 8 + srcPos >= 16"));
		}
		for i in 0..n_bytes {
			/* final */ let shift: i32 = i * Byte::SIZE + src_pos;
			dst[dst_pos + i] = (0xff & src /* signed */ >> shift) as i8;
		}
		return dst;
	}

	/// Converts a short into an array of char using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src     the short to convert.
	/// @param srcPos  the position in {@code src}, in bits, from where to start the conversion.
	/// @param dstInit the initial value for the result String.
	/// @param dstPos  the position in {@code dst} where to copy the result.
	/// @param nHexs   the number of chars to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws IllegalArgumentException        if {@code (nHexs - 1) * 4 + srcPos >= 16}.
	/// @throws StringIndexOutOfBoundsException if {@code dst.init.length() < dstPos}.
	pub fn short_to_hex(src: i16, src_pos: i32, dst_init: &java::lang::String, dst_pos: i32, n_hexs: i32) -> java::lang::String {
		if 0 == n_hexs {
			return dst_init;
		}
		if (n_hexs - 1) * 4 + src_pos >= Short::SIZE {
			return Err(IllegalArgumentException::new("(nHexs - 1) * 4 + srcPos >= 16"));
		}
		/* final */ let sb: StringBuilder = StringBuilder::new(dst_init);
		let mut append: i32 = sb.length();
		for i in 0..n_hexs {
			/* final */ let shift: i32 = i * 4 + src_pos;
			/* final */ let bits: i32 = 0xF & src /* signed */ >> shift;
			if dst_pos + i == append {
				append += 1;
				sb.append(&crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			} else {
				sb.setCharAt(dst_pos + i, &crate::org::apache::commons::lang3::conversion::Conversion::int_to_hex_digit(bits)?);
			}
		}
		return sb.toString();
	}

	/// Converts UUID into an array of byte using the default (little-endian, LSB0) byte and bit ordering.
	/// @param src    the UUID to convert.
	/// @param dst    the destination array.
	/// @param dstPos the position in {@code dst} where to copy the result.
	/// @param nBytes the number of bytes to copy to {@code dst}, must be smaller or equal to the width of the input (from srcPos to MSB).
	/// @return {@code dst}.
	/// @throws NullPointerException           if {@code dst} is {@code null}.
	/// @throws IllegalArgumentException       if {@code nBytes > 16}.
	/// @throws ArrayIndexOutOfBoundsException if {@code dstPos + nBytes > dst.length}.
	pub fn uuid_to_byte_array(src: &java::util::UUID, dst: &[i8], dst_pos: i32, n_bytes: i32) -> &[i8] {
		if 0 == n_bytes {
			return dst;
		}
		if n_bytes > 16 {
			return Err(IllegalArgumentException::new("nBytes > 16"));
		}
		crate::org::apache::commons::lang3::conversion::Conversion::long_to_byte_array(&src.getMostSignificantBits(), 0, dst, dst_pos, &Math::min(n_bytes, 8))?;
		if n_bytes >= 8 {
			crate::org::apache::commons::lang3::conversion::Conversion::long_to_byte_array(&src.getLeastSignificantBits(), 0, dst, dst_pos + 8, n_bytes - 8)?;
		}
		return dst;
	}

	pub fn new() -> crate::org::apache::commons::lang3::conversion::Conversion {
		let mut self_ = Conversion;
	// empty
		self_
	}
}

static TTTT: &[bool] = &[true, true, true, true];

static FTTT: &[bool] = &[false, true, true, true];

static TFTT: &[bool] = &[true, false, true, true];

static FFTT: &[bool] = &[false, false, true, true];

static TTFT: &[bool] = &[true, true, false, true];

static FTFT: &[bool] = &[false, true, false, true];

static TFFT: &[bool] = &[true, false, false, true];

static FFFT: &[bool] = &[false, false, false, true];

static TTTF: &[bool] = &[true, true, true, false];

static FTTF: &[bool] = &[false, true, true, false];

static TFTF: &[bool] = &[true, false, true, false];

static FFTF: &[bool] = &[false, false, true, false];

static TTFF: &[bool] = &[true, true, false, false];

static FTFF: &[bool] = &[false, true, false, false];

static TFFF: &[bool] = &[true, false, false, false];

static FFFF: &[bool] = &[false, false, false, false];