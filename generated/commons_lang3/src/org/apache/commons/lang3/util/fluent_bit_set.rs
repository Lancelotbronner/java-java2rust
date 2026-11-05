use java::io::Serializable;
use java::util::BitSet;
use java::util::Objects;
use java::util::stream::IntStream;

/// A fluent {@link BitSet} with additional operations.
/// <p>
/// Originally from Apache Commons VFS with more added to act as a fluent replacement for {@link java.util.BitSet}.
/// </p>
/// @since 3.13.0
pub struct FluentBitSet {
	bit_set: java::util::BitSet,
}

impl FluentBitSet {
	const serialVersionUID: i64 = 1;

	pub fn new() -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		let mut self_ = FluentBitSet::new(BitSet::new());
		self_
	}

	pub fn new(set: &java::util::BitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		let mut self_ = FluentBitSet {
			bit_set: null,
		};

		self_.bitSet = Objects::requireNonNull(set, "set");
		self_
	}

	pub fn new(nbits: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		let mut self_ = FluentBitSet::new(BitSet::new(nbits));
		self_
	}

	/// Performs a logical <strong>AND</strong> of this target bit set with the argument bit set. This bit set is modified so that each
	/// bit in it has the value {@code true} if and only if it both initially had the value {@code true} and the
	/// corresponding bit in the bit set argument also had the value {@code true}.
	/// @param set a bit set.
	/// @return {@code this} instance.
	pub fn and(&self, set: &java::util::BitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.and(set);
		return self;
	}

	/// Performs a logical <strong>AND</strong> of this target bit set with the argument bit set. This bit set is modified so that each
	/// bit in it has the value {@code true} if and only if it both initially had the value {@code true} and the
	/// corresponding bit in the bit set argument also had the value {@code true}.
	/// @param set a bit set.
	/// @return {@code this} instance.
	pub fn and(&self, set: &crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.and(set.bitSet);
		return self;
	}

	/// Clears all of the bits in this {@link BitSet} whose corresponding bit is set in the specified {@link BitSet}.
	/// @param set the {@link BitSet} with which to mask this {@link BitSet}.
	/// @return {@code this} instance.
	pub fn and_not(&self, set: &java::util::BitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.andNot(set);
		return self;
	}

	/// Clears all of the bits in this {@link BitSet} whose corresponding bit is set in the specified {@link BitSet}.
	/// @param set the {@link BitSet} with which to mask this {@link BitSet}.
	/// @return {@code this} instance.
	pub fn and_not(&self, set: &crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bitSet.andNot(set.bitSet);
		return self;
	}

	/// Gets the wrapped bit set.
	/// @return the wrapped bit set.
	pub fn bit_set(&self) -> java::util::BitSet {
		return self.bit_set;
	}

	/// Returns the number of bits set to {@code true} in this {@link BitSet}.
	/// @return the number of bits set to {@code true} in this {@link BitSet}.
	pub fn cardinality(&self) -> i32 {
		return self.bit_set.cardinality();
	}

	/// Sets all of the bits in this BitSet to {@code false}.
	/// @return {@code this} instance.
	pub fn clear(&self) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.clear();
		return self;
	}

	/// Sets the bits specified by the indexes to {@code false}.
	/// @param bitIndexArray the index of the bit to be cleared.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	/// @return {@code this} instance.
	pub fn clear(&self, bit_index_array: &[i32]) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		for /* final */ e in bit_index_array {
			self.bitSet.clear(e);
		}
		return self;
	}

	/// Sets the bit specified by the index to {@code false}.
	/// @param bitIndex the index of the bit to be cleared.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	/// @return {@code this} instance.
	pub fn clear(&self, bit_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.clear(bit_index);
		return self;
	}

	/// Sets the bits from the specified {@code fromIndex} (inclusive) to the specified {@code toIndex} (exclusive) to
	/// {@code false}.
	/// @param fromIndex index of the first bit to be cleared.
	/// @param toIndex index after the last bit to be cleared.
	/// @throws IndexOutOfBoundsException if {@code fromIndex} is negative, or {@code toIndex} is negative, or
	/// {@code fromIndex} is larger than {@code toIndex}.
	/// @return {@code this} instance.
	pub fn clear(&self, from_index: i32, to_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.clear(from_index, to_index);
		return self;
	}

	/// Cloning this {@link BitSet} produces a new {@link BitSet} that is equal to it. The clone of the bit set is another
	/// bit set that has exactly the same bits set to {@code true} as this bit set.
	/// @return a clone of this bit set
	/// @see #size()
	pub fn clone(&self) -> java::lang::Object {
		return FluentBitSet::new(self.bit_set.clone() as BitSet);
	}

	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if self == obj {
			return true;
		}
		if !(java::lang::instance_of::<FluentBitSet>(obj)) {
			return false;
		}
		/* final */ let other: FluentBitSet = obj as FluentBitSet;
		return Objects::equals(self.bit_set, other.bitSet);
	}

	/// Sets the bit at the specified index to the complement of its current value.
	/// @param bitIndex the index of the bit to flip.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	/// @return {@code this} instance.
	pub fn flip(&self, bit_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.flip(bit_index);
		return self;
	}

	/// Sets each bit from the specified {@code fromIndex} (inclusive) to the specified {@code toIndex} (exclusive) to the
	/// complement of its current value.
	/// @param fromIndex index of the first bit to flip.
	/// @param toIndex index after the last bit to flip.
	/// @throws IndexOutOfBoundsException if {@code fromIndex} is negative, or {@code toIndex} is negative, or
	/// {@code fromIndex} is larger than {@code toIndex}.
	/// @return {@code this} instance.
	pub fn flip(&self, from_index: i32, to_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.flip(from_index, to_index);
		return self;
	}

	/// Gets the value of the bit with the specified index. The value is {@code true} if the bit with the index
	/// {@code bitIndex} is currently set in this {@link BitSet}; otherwise, the result is {@code false}.
	/// @param bitIndex the bit index.
	/// @return the value of the bit with the specified index.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	pub fn get(&self, bit_index: i32) -> bool {
		return self.bit_set.get(bit_index);
	}

	/// Gets a new {@link BitSet} composed of bits from this {@link BitSet} from {@code fromIndex} (inclusive) to
	/// {@code toIndex} (exclusive).
	/// @param fromIndex index of the first bit to include.
	/// @param toIndex index after the last bit to include.
	/// @return a new {@link BitSet} from a range of this {@link BitSet}.
	/// @throws IndexOutOfBoundsException if {@code fromIndex} is negative, or {@code toIndex} is negative, or
	/// {@code fromIndex} is larger than {@code toIndex}.
	pub fn get(&self, from_index: i32, to_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		return FluentBitSet::new(&self.bit_set.get(from_index, to_index));
	}

	pub fn hash_code(&self) -> i32 {
		return self.bit_set.hashCode();
	}

	/// Returns true if the specified {@link BitSet} has any bits set to {@code true} that are also set to {@code true} in
	/// this {@link BitSet}.
	/// @param set {@link BitSet} to intersect with.
	/// @return boolean indicating whether this {@link BitSet} intersects the specified {@link BitSet}.
	pub fn intersects(&self, set: &java::util::BitSet) -> bool {
		return self.bit_set.intersects(set);
	}

	/// Returns true if the specified {@link BitSet} has any bits set to {@code true} that are also set to {@code true} in
	/// this {@link BitSet}.
	/// @param set {@link BitSet} to intersect with.
	/// @return boolean indicating whether this {@link BitSet} intersects the specified {@link BitSet}.
	pub fn intersects(&self, set: &crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet) -> bool {
		return self.bit_set.intersects(set.bitSet);
	}

	/// Tests whether if this {@link BitSet} contains no bits that are set to {@code true}.
	/// @return boolean indicating whether this {@link BitSet} is empty.
	pub fn is_empty(&self) -> bool {
		return self.bit_set.isEmpty();
	}

	/// Returns the "logical size" of this {@link BitSet}: the index of the highest set bit in the {@link BitSet} plus one.
	/// Returns zero if the {@link BitSet} contains no set bits.
	/// @return the logical size of this {@link BitSet}.
	pub fn length(&self) -> i32 {
		return self.bit_set.length();
	}

	/// Returns the index of the first bit that is set to {@code false} that occurs on or after the specified starting index.
	/// @param fromIndex the index to start checking from (inclusive).
	/// @return the index of the next clear bit.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	pub fn next_clear_bit(&self, from_index: i32) -> i32 {
		return self.bit_set.nextClearBit(from_index);
	}

	/// Returns the index of the first bit that is set to {@code true} that occurs on or after the specified starting index.
	/// If no such bit exists then {@code -1} is returned.
	/// <p>
	/// To iterate over the {@code true} bits in a {@link BitSet}, use the following loop:
	/// </p>
	/// <pre>
	/// {@code
	/// for (int i = bs.nextSetBit(0); i >= 0; i = bs.nextSetBit(i+1)) {
	/// // operate on index i here
	/// if (i == Integer.MAX_VALUE) {
	/// break; // or (i+1) would overflow
	/// }
	/// }}
	/// </pre>
	/// @param fromIndex the index to start checking from (inclusive).
	/// @return the index of the next set bit, or {@code -1} if there is no such bit.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	pub fn next_set_bit(&self, from_index: i32) -> i32 {
		return self.bit_set.nextSetBit(from_index);
	}

	/// Performs a logical <strong>OR</strong> of this bit set with the bit set argument. This bit set is modified so that a bit in it
	/// has the value {@code true} if and only if it either already had the value {@code true} or the corresponding bit in
	/// the bit set argument has the value {@code true}.
	/// @param set a bit set.
	/// @return {@code this} instance.
	pub fn or(&self, set: &java::util::BitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.or(set);
		return self;
	}

	/// Performs a logical <strong>OR</strong> of this bit set with the bit set arguments. This bit set is modified so that a bit in it
	/// has the value {@code true} if and only if it either already had the value {@code true} or the corresponding bit in
	/// the bit set argument has the value {@code true}.
	/// @param set a bit set.
	/// @return {@code this} instance.
	pub fn or(&self, set: &[crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet]) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		for /* final */ e in set {
			self.bitSet.or(e.bitSet);
		}
		return self;
	}

	/// Performs a logical <strong>OR</strong> of this bit set with the bit set argument. This bit set is modified so that a bit in it
	/// has the value {@code true} if and only if it either already had the value {@code true} or the corresponding bit in
	/// the bit set argument has the value {@code true}.
	/// @param set a bit set.
	/// @return {@code this} instance.
	pub fn or(&self, set: &crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bitSet.or(set.bitSet);
		return self;
	}

	/// Returns the index of the nearest bit that is set to {@code false} that occurs on or before the specified starting
	/// index. If no such bit exists, or if {@code -1} is given as the starting index, then {@code -1} is returned.
	/// @param fromIndex the index to start checking from (inclusive).
	/// @return the index of the previous clear bit, or {@code -1} if there is no such bit.
	/// @throws IndexOutOfBoundsException if the specified index is less than {@code -1}.
	pub fn previous_clear_bit(&self, from_index: i32) -> i32 {
		return self.bit_set.previousClearBit(from_index);
	}

	/// Returns the index of the nearest bit that is set to {@code true} that occurs on or before the specified starting
	/// index. If no such bit exists, or if {@code -1} is given as the starting index, then {@code -1} is returned.
	/// <p>
	/// To iterate over the {@code true} bits in a {@link BitSet}, use the following loop:
	/// <pre>
	/// {@code
	/// for (int i = bs.length(); (i = bs.previousSetBit(i-1)) >= 0; ) {
	/// // operate on index i here
	/// }}
	/// </pre>
	/// @param fromIndex the index to start checking from (inclusive)
	/// @return the index of the previous set bit, or {@code -1} if there is no such bit
	/// @throws IndexOutOfBoundsException if the specified index is less than {@code -1}
	pub fn previous_set_bit(&self, from_index: i32) -> i32 {
		return self.bit_set.previousSetBit(from_index);
	}

	/// Sets the bit at the specified indexes to {@code true}.
	/// @param bitIndexArray a bit index array.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	/// @return {@code this} instance.
	pub fn set(&self, bit_index_array: &[i32]) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		for /* final */ e in bit_index_array {
			self.bit_set.set(e);
		}
		return self;
	}

	/// Sets the bit at the specified index to {@code true}.
	/// @param bitIndex a bit index
	/// @throws IndexOutOfBoundsException if the specified index is negative
	/// @return {@code this} instance.
	pub fn set(&self, bit_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.set(bit_index);
		return self;
	}

	/// Sets the bit at the specified index to the specified value.
	/// @param bitIndex a bit index.
	/// @param value a boolean value to set.
	/// @throws IndexOutOfBoundsException if the specified index is negative.
	/// @return {@code this} instance.
	pub fn set(&self, bit_index: i32, value: bool) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.set(bit_index, value);
		return self;
	}

	/// Sets the bits from the specified {@code fromIndex} (inclusive) to the specified {@code toIndex} (exclusive) to
	/// {@code true}.
	/// @param fromIndex index of the first bit to be set.
	/// @param toIndex index after the last bit to be set.
	/// @throws IndexOutOfBoundsException if {@code fromIndex} is negative, or {@code toIndex} is negative, or
	/// {@code fromIndex} is larger than {@code toIndex}.
	/// @return {@code this} instance.
	pub fn set(&self, from_index: i32, to_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.set(from_index, to_index);
		return self;
	}

	/// Sets the bits from the specified {@code fromIndex} (inclusive) to the specified {@code toIndex} (exclusive) to the
	/// specified value.
	/// @param fromIndex index of the first bit to be set.
	/// @param toIndex index after the last bit to be set.
	/// @param value value to set the selected bits to.
	/// @throws IndexOutOfBoundsException if {@code fromIndex} is negative, or {@code toIndex} is negative, or
	/// {@code fromIndex} is larger than {@code toIndex}.
	/// @return {@code this} instance.
	pub fn set(&self, from_index: i32, to_index: i32, value: bool) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.set(from_index, to_index, value);
		return self;
	}

	/// Sets the bits from the specified {@code fromIndex} (inclusive) to the specified {@code toIndex} (inclusive) to
	/// {@code true}.
	/// @param fromIndex index of the first bit to be set
	/// @param toIndex index of the last bit to be set
	/// @throws IndexOutOfBoundsException if {@code fromIndex} is negative, or {@code toIndex} is negative, or
	/// {@code fromIndex} is larger than {@code toIndex}
	/// @return {@code this} instance.
	pub fn set_inclusive(&self, from_index: i32, to_index: i32) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.set(from_index, to_index + 1);
		return self;
	}

	/// Returns the number of bits of space actually in use by this {@link BitSet} to represent bit values. The maximum
	/// element in the set is the size - 1st element.
	/// @return the number of bits currently in this bit set.
	pub fn size(&self) -> i32 {
		return self.bit_set.size();
	}

	/// Returns a stream of indices for which this {@link BitSet} contains a bit in the set state. The indices are returned
	/// in order, from lowest to highest. The size of the stream is the number of bits in the set state, equal to the value
	/// returned by the {@link #cardinality()} method.
	/// <p>
	/// The bit set must remain constant during the execution of the terminal stream operation. Otherwise, the result of the
	/// terminal stream operation is undefined.
	/// </p>
	/// @return a stream of integers representing set indices.
	/// @since 1.8
	pub fn stream(&self) -> java::util::stream::IntStream {
		return self.bit_set.stream();
	}

	/// Returns a new byte array containing all the bits in this bit set.
	/// <p>
	/// More precisely, if:
	/// </p>
	/// <ol>
	/// <li>{@code byte[] bytes = s.toByteArray();}</li>
	/// <li>then {@code bytes.length == (s.length()+7)/8} and</li>
	/// <li>{@code s.get(n) == ((bytes[n/8] & (1<<(n%8))) != 0)}</li>
	/// <li>for all {@code n < 8 * bytes.length}.</li>
	/// </ol>
	/// @return a byte array containing a little-endian representation of all the bits in this bit set
	pub fn to_byte_array(&self) -> &[i8] {
		return self.bit_set.toByteArray();
	}

	/// Returns a new byte array containing all the bits in this bit set.
	/// <p>
	/// More precisely, if:
	/// </p>
	/// <ol>
	/// <li>{@code long[] longs = s.toLongArray();}</li>
	/// <li>then {@code longs.length == (s.length()+63)/64} and</li>
	/// <li>{@code s.get(n) == ((longs[n/64] & (1L<<(n%64))) != 0)}</li>
	/// <li>for all {@code n < 64 * longs.length}.</li>
	/// </ol>
	/// @return a byte array containing a little-endian representation of all the bits in this bit set
	pub fn to_long_array(&self) -> &[i64] {
		return self.bit_set.toLongArray();
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.bit_set.toString();
	}

	/// Performs a logical <strong>XOR</strong> of this bit set with the bit set argument. This bit set is modified so that a bit in it
	/// has the value {@code true} if and only if one of the following statements holds:
	/// <ul>
	/// <li>The bit initially has the value {@code true}, and the corresponding bit in the argument has the value
	/// {@code false}.
	/// <li>The bit initially has the value {@code false}, and the corresponding bit in the argument has the value
	/// {@code true}.
	/// </ul>
	/// @param set a bit set
	/// @return {@code this} instance.
	pub fn xor(&self, set: &java::util::BitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.xor(set);
		return self;
	}

	/// Performs a logical <strong>XOR</strong> of this bit set with the bit set argument. This bit set is modified so that a bit in it
	/// has the value {@code true} if and only if one of the following statements holds:
	/// <ul>
	/// <li>The bit initially has the value {@code true}, and the corresponding bit in the argument has the value
	/// {@code false}.
	/// <li>The bit initially has the value {@code false}, and the corresponding bit in the argument has the value
	/// {@code true}.
	/// </ul>
	/// @param set a bit set
	/// @return {@code this} instance.
	pub fn xor(&self, set: &crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet) -> crate::org::apache::commons::lang3::util::fluent_bit_set::FluentBitSet {
		self.bit_set.xor(set.bitSet);
		return self;
	}
}

impl java::lang::Cloneable for FluentBitSet {}

impl java::io::Serializable for FluentBitSet {}