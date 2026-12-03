use java::util::Objects;
use java::util::Random;

/// Generates random integers of specific bit length.
/// <p>
/// It is more efficient than calling Random.nextInt(1 << nbBits). It uses a cache of cacheSize random bytes that it replenishes when it gets empty. This is
/// especially beneficial for SecureRandom Drbg implementations, which incur a constant cost at each randomness generation.
/// </p>
/// <p>
/// Used internally by RandomStringUtils.
/// </p>
/// <p>
/// #NotThreadSafe#
/// </p>
struct CachedRandomBits {
	random: java::util::Random,
	cache: &[i8],
	bit_index: i32,
}

impl CachedRandomBits {
	const MAX_CACHE_SIZE: i32 = Integer::MAX_VALUE /* signed */ >> 3;

	const MAX_BITS: i32 = 32;

	const BIT_INDEX_MASK: i32 = 0x7;

	const BITS_PER_BYTE: i32 = 8;

	fn new(cache_size: i32, random: &java::util::Random) /* thrown(java.lang.IllegalArgumentException) */ -> crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits {
		let mut self_ = CachedRandomBits {
			random: null,
			cache: null,
			bit_index: 0,
		};

		if cache_size <= 0 {
			return Err(IllegalArgumentException::new("cacheSize must be positive"));
		}
		self_.cache = if cache_size <= crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::MAX_CACHE_SIZE { &[0; cache_size] } else { [0; crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::MAX_CACHE_SIZE] };
		self_.random = Objects::requireNonNull(random, "random");
		self_.random.nextBytes(self_.cache);
		self_.bitIndex = 0;
		self_
	}

	/// Generates a random integer with the specified number of bits.
	/// <p>This method efficiently generates random bits by using a byte cache and bit manipulation:
	/// <ul>
	/// <li>Uses a byte array cache to avoid frequent calls to the underlying random number generator</li>
	/// <li>Extracts bits from each byte using bit shifting and masking</li>
	/// <li>Handles partial bytes to avoid wasting random bits</li>
	/// <li>Accumulates bits until the requested number is reached</li>
	/// </ul>
	/// </p>
	/// @param bits number of bits to generate, MUST be between 1 and 32 (inclusive)
	/// @return random integer containing exactly the requested number of random bits
	/// @throws IllegalArgumentException if bits is not between 1 and 32
	pub fn next_bits(&mut self, bits: i32) -> i32 {
		if bits > crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::MAX_BITS || bits <= 0 {
			return Err(IllegalArgumentException::new("number of bits must be between 1 and " + crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::MAX_BITS));
		}
		let mut result: i32 = 0;
		// number of generated bits up to now
		let mut generated_bits: i32 = 0;
		while generated_bits < bits {
			// Convert bitIndex to byte index by dividing by 8 (right shift by 3)
			if self.bit_index /* signed */ >> 3 >= self.cache.length {
				// This should only happen if the bitIndex is exactly matching the cache length
				assert!(self.bit_index == self.cache.length * crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::BITS_PER_BYTE);
				self.random.nextBytes(self.cache);
				self.bit_index = 0;
			}
			// Calculate how many bits we can extract from the current byte
			// 1. Get current position within byte (0-7) using bitIndex & 0x7
			// 2. Calculate remaining bits in byte: 8 - (position within byte)
			// 3. Take minimum of remaining bits in byte and bits still needed
			/* final */ let generated_bits_in_iteration: i32 = Math::min(crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::BITS_PER_BYTE - (self.bit_index & crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::BIT_INDEX_MASK), bits - generated_bits);
			// Shift existing result left to make room for new bits
			result = result << generated_bits_in_iteration;
			// Extract and append new bits:
			// 1. Get byte from cache (bitIndex >> 3 converts bit index to byte index)
			// 2. Shift right by bit position within byte (bitIndex & 0x7)
			// 3. Mask to keep only the bits we want ((1 << generatedBitsInIteration) - 1)
			result |= self.cache[self.bit_index /* signed */ >> 3] /* signed */ >> (self.bit_index & crate::org::apache::commons::lang3::cached_random_bits::CachedRandomBits::BIT_INDEX_MASK) & ((1 << generated_bits_in_iteration) - 1);
			// Update counters
			generated_bits += generated_bits_in_iteration;
			self.bit_index += generated_bits_in_iteration;
		}
		return result;
	}
}