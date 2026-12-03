use java::security::SecureRandom;
use java::security::Security;
use java::util::Random;
use java::util::concurrent::ThreadLocalRandom;
use java::util::function::Supplier;

/// Generates random {@link String}s.
/// <p>
/// Use {@link #secure()} to get the singleton instance based on {@link SecureRandom#SecureRandom()} which uses a secure random number generator implementing the
/// default random number algorithm.
/// </p>
/// <p>
/// Use {@link #secureStrong()} to get the singleton instance based on {@link SecureRandom#getInstanceStrong()} which uses an instance that was selected by using
/// the algorithms/providers specified in the {@code securerandom.strongAlgorithms} {@link Security} property.
/// </p>
/// <p>
/// Use {@link #insecure()} to get the singleton instance based on {@link ThreadLocalRandom#current()} <strong>which is not cryptographically secure</strong>. In addition,
/// instances do not use a cryptographically random seed unless the {@linkplain System#getProperty system property} {@code java.util.secureRandomSeed} is set to
/// {@code true}.
/// </p>
/// <p>
/// Starting in version 3.17.0, the method {@link #secure()} uses {@link SecureRandom#SecureRandom()} instead of {@link SecureRandom#getInstanceStrong()}, and
/// adds {@link #secureStrong()}.
/// </p>
/// <p>
/// Starting in version 3.16.0, this class uses {@link #secure()} for static methods and adds {@link #insecure()}.
/// </p>
/// <p>
/// Starting in version 3.15.0, this class uses {@link SecureRandom#getInstanceStrong()} for static methods.
/// </p>
/// <p>
/// Before version 3.15.0, this class used {@link ThreadLocalRandom#current()} for static methods, which is not cryptographically secure.
/// </p>
/// <p>
/// RandomStringUtils is intended for simple use cases. For more advanced use cases consider using Apache Commons Text's
/// <a href= "https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/RandomStringGenerator.html"> RandomStringGenerator</a>
/// instead.
/// </p>
/// <p>
/// The Apache Commons project provides <a href="https://commons.apache.org/proper/commons-rng/">Commons RNG</a> dedicated to pseudo-random number generation,
/// that may be a better choice for applications with more stringent requirements (performance and/or correctness).
/// </p>
/// <p>
/// Note that <em>private high surrogate</em> characters are ignored. These are Unicode characters that fall between the values 56192 (db80) and 56319 (dbff) as
/// we don't know how to handle them. High and low surrogates are correctly dealt with - that is if a high surrogate is randomly chosen, 55296 (d800) to 56191
/// (db7f) then it is followed by a low surrogate. If a low surrogate is chosen, 56320 (dc00) to 57343 (dfff) then it is placed after a randomly chosen high
/// surrogate.
/// </p>
/// <p>
/// #ThreadSafe#
/// </p>
/// @see #secure()
/// @see #secureStrong()
/// @see #insecure()
/// @see SecureRandom#SecureRandom()
/// @see SecureRandom#getInstanceStrong()
/// @see ThreadLocalRandom#current()
/// @see RandomUtils
/// @since 1.0
pub struct RandomStringUtils {
	random: java::util::function::Supplier,
}

impl RandomStringUtils {
	const ASCII_0: i32 = '0';

	const ASCII_9: i32 = '9';

	const ASCII_A: i32 = 'A';

	const ASCII_z: i32 = 'z';

	const CACHE_PADDING_BITS: i32 = 3;

	const BITS_TO_BYTES_DIVISOR: i32 = 5;

	const BASE_CACHE_SIZE_PADDING: i32 = 10;

	/// Gets the singleton instance based on {@link ThreadLocalRandom#current()}; <b>which is not cryptographically
	/// secure</b>; use {@link #secure()} to use an algorithms/providers specified in the
	/// {@code securerandom.strongAlgorithms} {@link Security} property.
	/// <p>
	/// The method {@link ThreadLocalRandom#current()} is called on-demand.
	/// </p>
	/// @return the singleton instance based on {@link ThreadLocalRandom#current()}.
	/// @see ThreadLocalRandom#current()
	/// @see #secure()
	/// @since 3.16.0
	pub fn insecure() -> crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils {
		return crate::org::apache::commons::lang3::random_string_utils::INSECURE;
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of all characters.
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #next(int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random(count: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next(count);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of alpha-numeric characters as indicated by the arguments.
	/// </p>
	/// @param count   the length of random string to create.
	/// @param letters if {@code true}, generated string may include alphabetic characters.
	/// @param numbers if {@code true}, generated string may include numeric characters.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #next(int, boolean, boolean)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random(count: i32, letters: bool, numbers: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next(count, letters, numbers);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters specified.
	/// </p>
	/// @param count the length of random string to create.
	/// @param chars the character array containing the set of characters to use, may be null.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #next(int, char...)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random(count: i32, chars: &[u16]) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next(count, chars);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of alpha-numeric characters as indicated by the arguments.
	/// </p>
	/// @param count   the length of random string to create.
	/// @param start   the position in set of chars to start at.
	/// @param end     the position in set of chars to end before.
	/// @param letters if {@code true}, generated string may include alphabetic characters.
	/// @param numbers if {@code true}, generated string may include numeric characters.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #next(int, int, int, boolean, boolean)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random(count: i32, start: i32, end: i32, letters: bool, numbers: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next(count, start, end, letters, numbers);
	}

	/// Creates a random string based on a variety of options, using default source of randomness.
	/// <p>
	/// This method has exactly the same semantics as {@link #random(int,int,int,boolean,boolean,char[],Random)}, but
	/// instead of using an externally supplied source of randomness, it uses the internal static {@link Random}
	/// instance.
	/// </p>
	/// @param count   the length of random string to create.
	/// @param start   the position in set of chars to start at.
	/// @param end     the position in set of chars to end before.
	/// @param letters if {@code true}, generated string may include alphabetic characters.
	/// @param numbers if {@code true}, generated string may include numeric characters.
	/// @param chars   the set of chars to choose randoms from. If {@code null}, then it will use the set of all chars.
	/// @return the random string.
	/// @throws ArrayIndexOutOfBoundsException if there are not {@code (end - start) + 1} characters in the set array.
	/// @throws IllegalArgumentException       if {@code count} &lt; 0.
	/// @deprecated Use {@link #next(int, int, int, boolean, boolean, char...)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random(count: i32, start: i32, end: i32, letters: bool, numbers: bool, chars: &[u16]) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next(count, start, end, letters, numbers, chars);
	}

	/// Creates a random string based on a variety of options, using supplied source of randomness.
	/// <p>
	/// If start and end are both {@code 0}, start and end are set to {@code ' '} and {@code 'z'}, the ASCII printable
	/// characters, will be used, unless letters and numbers are both {@code false}, in which case, start and end are set
	/// to {@code 0} and {@link Character#MAX_CODE_POINT}.
	/// <p>
	/// If set is not {@code null}, characters between start and end are chosen.
	/// </p>
	/// <p>
	/// This method accepts a user-supplied {@link Random} instance to use as a source of randomness. By seeding a single
	/// {@link Random} instance with a fixed seed and using it for each call, the same random sequence of strings can be
	/// generated repeatedly and predictably.
	/// </p>
	/// @param count   the length of random string to create.
	/// @param start   the position in set of chars to start at (inclusive).
	/// @param end     the position in set of chars to end before (exclusive).
	/// @param letters if {@code true}, generated string may include alphabetic characters.
	/// @param numbers if {@code true}, generated string may include numeric characters.
	/// @param chars   the set of chars to choose randoms from, must not be empty. If {@code null}, then it will use the
	/// set of all chars.
	/// @param random  a source of randomness.
	/// @return the random string.
	/// @throws ArrayIndexOutOfBoundsException if there are not {@code (end - start) + 1} characters in the set array.
	/// @throws IllegalArgumentException       if {@code count} &lt; 0 or the provided chars array is empty.
	/// @since 2.0
	pub fn random(mut count: i32, mut start: i32, mut end: i32, letters: bool, numbers: bool, chars: &[u16], random: &java::util::Random) -> java::lang::String {
		if count == 0 {
			return crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY;
		}
		if count < 0 {
			return Err(IllegalArgumentException::new("Requested random string length " + count + " is less than 0."));
		}
		if chars != null && chars.length == 0 {
			return Err(IllegalArgumentException::new("The chars array must not be empty"));
		}
		if start == 0 && end == 0 {
			if chars != null {
				end = chars.length;
			} else if !letters && !numbers {
				end = Character::MAX_CODE_POINT;
			} else {
				end = 'z' + 1;
				start = ' ';
			}
		} else if end <= start {
			return Err(IllegalArgumentException::new("Parameter end (" + end + ") must be greater than start (" + start + ")"));
		} else if start < 0 || end < 0 {
			return Err(IllegalArgumentException::new("Character positions MUST be >= 0"));
		}
		if end > Character::MAX_CODE_POINT {
			// Technically, it should be `Character.MAX_CODE_POINT+1` as `end` is excluded
			// But the character `Character.MAX_CODE_POINT` is private use, so it would anyway be excluded
			end = Character::MAX_CODE_POINT;
		}
		// Optimizations and tests when chars == null and using ASCII characters (end <= 0x7f)
		if chars == null && end <= 0x7f {
			// picking a 6-bit integer and only rejecting with probability 2 / 64 = 1 / 32
			if letters && numbers && start <= crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_0 && end >= crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_z + 1 {
				return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::random(count, 0, 0, false, false, crate::org::apache::commons::lang3::random_string_utils::ALPHANUMERICAL_CHARS, random)?;
			}
			if numbers && end <= crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_0 || letters && end <= crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_A {
				return Err(IllegalArgumentException::new("Parameter end (" + end + ") must be greater then (" + crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_0 + ") for generating digits " + "or greater then (" + crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_A + ") for generating letters."));
			}
			// even after this optimization.
			if letters && numbers {
				start = Math::max(crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_0, start);
				end = Math::min(crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_z + 1, end);
			} else if numbers {
				// just numbers, no letters
				start = Math::max(crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_0, start);
				end = Math::min(crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_9 + 1, end);
			} else if letters {
				// just letters, no numbers
				start = Math::max(crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_A, start);
				end = Math::min(crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::ASCII_z + 1, end);
			}
		}
		/* final */ let builder: StringBuilder = StringBuilder::new(count);
		/* final */ let gap: i32 = end - start;
		/* final */ let gap_bits: i32 = Integer::SIZE - Integer::numberOfLeadingZeros(gap);
		// The size of the cache we use is an heuristic:
		// about twice the number of bytes required if no rejection
		// Ideally the cache size depends on multiple factor, including the cost of generating x bytes
		// of randomness as well as the probability of rejection. It is however not easy to know
		// those values programmatically for the general case.
		// Calculate cache size:
		// 1. Multiply count by bits needed per character (gapBits)
		// 2. Add padding bits (3) to handle partial bytes
		// 3. Divide by 5 to convert to bytes (normally this would be by 8, dividing by 5 allows for about 60% extra space)
		// 4. Add base padding (10) to handle small counts efficiently
		// 5. Ensure we don't exceed Integer.MAX_VALUE / 5 + 10 to provide a good balance between overflow prevention and
		//    making the cache extremely large
		/* final */ let desired_cache_size: i64 = (count as i64 * gap_bits + crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::CACHE_PADDING_BITS) / crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::BITS_TO_BYTES_DIVISOR + crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::BASE_CACHE_SIZE_PADDING;
		/* final */ let cache_size: i32 = Math::min(desired_cache_size, Integer::MAX_VALUE / crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::BITS_TO_BYTES_DIVISOR + crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::BASE_CACHE_SIZE_PADDING) as i32;
		/* final */ let arb: CachedRandomBits = CachedRandomBits::new(cache_size, random);
		while { let count_ = count; count -= 1; count_ } != 0 {
			// Generate a random value between start (included) and end (excluded)
			/* final */ let random_value: i32 = arb.next_bits(gap_bits)? + start;
			// Rejection sampling if value too large
			if random_value >= end {
				count += 1;
				continue;
			}
			/* final */ let mut code_point: i32;
			if chars == null {
				code_point = random_value;
				match Character::getType(code_point) {
					Character::UNASSIGNED => {
					},
					Character::PRIVATE_USE => {
					},
					Character::SURROGATE => {
						count += 1;
						continue;
					}
				}
			} else {
				code_point = chars[random_value];
			}
			/* final */ let number_of_chars: i32 = Character::charCount(code_point);
			if count == 0 && number_of_chars > 1 {
				count += 1;
				continue;
			}
			if letters && Character::isLetter(code_point) || numbers && Character::isDigit(code_point) || !letters && !numbers {
				builder.appendCodePoint(code_point);
				if number_of_chars == 2 {
					count -= 1;
				}
			} else {
				count += 1;
			}
		}
		return builder.toString();
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters specified by the string, must not be empty. If null, the set
	/// of all characters is used.
	/// </p>
	/// @param count the length of random string to create.
	/// @param chars the String containing the set of characters to use, may be null, but must not be empty.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0 or the string is empty.
	/// @deprecated Use {@link #next(int, String)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random(count: i32, chars: &java::lang::String) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next(count, chars);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #nextAlphabetic(int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_alphabetic(count: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_alphabetic(count);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z).
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	/// @deprecated Use {@link #nextAlphabetic(int, int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_alphabetic(min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_alphabetic(min_length_inclusive, max_length_exclusive);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z) and the digits 0-9.
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #nextAlphanumeric(int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_alphanumeric(count: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_alphanumeric(count);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z) and the digits 0-9.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	/// @deprecated Use {@link #nextAlphanumeric(int, int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_alphanumeric(min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_alphanumeric(min_length_inclusive, max_length_exclusive);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters whose ASCII value is between {@code 32} and {@code 126}
	/// (inclusive).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #nextAscii(int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_ascii(count: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_ascii(count);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of characters whose ASCII value is between {@code 32} and {@code 126}
	/// (inclusive).
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	/// @deprecated Use {@link #nextAscii(int, int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_ascii(min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_ascii(min_length_inclusive, max_length_exclusive);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters which match the POSIX [:graph:] regular expression character
	/// class. This class contains all visible ASCII characters (i.e. anything except spaces and control characters).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.5
	/// @deprecated Use {@link #nextGraph(int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_graph(count: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_graph(count);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of \p{Graph} characters.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	/// @deprecated Use {@link #nextGraph(int, int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_graph(min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_graph(min_length_inclusive, max_length_exclusive);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of numeric characters.
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @deprecated Use {@link #nextNumeric(int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_numeric(count: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_numeric(count);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of \p{Digit} characters.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	/// @deprecated Use {@link #nextNumeric(int, int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_numeric(min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_numeric(min_length_inclusive, max_length_exclusive);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters which match the POSIX [:print:] regular expression character
	/// class. This class includes all visible ASCII characters and spaces (i.e. anything except control characters).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.5
	/// @deprecated Use {@link #randomPrint(int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_print(count: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_print(count);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of \p{Print} characters.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	/// @deprecated Use {@link #randomPrint(int, int)} from {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn random_print(min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::secure().next_print(min_length_inclusive, max_length_exclusive);
	}

	/// Gets the singleton instance based on {@link SecureRandom#SecureRandom()} which uses a secure random number generator (RNG) implementing the default
	/// random number algorithm.
	/// <p>
	/// The method {@link SecureRandom#SecureRandom()} is called on-demand.
	/// </p>
	/// @return the singleton instance based on {@link SecureRandom#SecureRandom()}.
	/// @see SecureRandom#SecureRandom()
	/// @since 3.16.0
	pub fn secure() -> crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils {
		return crate::org::apache::commons::lang3::random_string_utils::SECURE;
	}

	/// Gets the singleton instance based on {@link SecureRandom#getInstanceStrong()} which uses an algorithms/providers
	/// specified in the {@code securerandom.strongAlgorithms} {@link Security} property.
	/// <p>
	/// The method {@link SecureRandom#getInstanceStrong()} is called on-demand.
	/// </p>
	/// @return the singleton instance based on {@link SecureRandom#getInstanceStrong()}.
	/// @see SecureRandom#getInstanceStrong()
	/// @since 3.17.0
	pub fn secure_strong() -> crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils {
		return crate::org::apache::commons::lang3::random_string_utils::SECURE_STRONG;
	}

	pub fn new() -> crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils {
		let mut self_ = RandomStringUtils::new(crate::org::apache::commons::lang3::random_string_utils::SECURE_SUPPLIER);
		self_
	}

	fn new(random: &java::util::function::Supplier) -> crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils {
		let mut self_ = RandomStringUtils {
			random: null,
		};

		self_.random = random;
		self_
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of all characters.
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.16.0
	pub fn next(&self, count: i32) -> java::lang::String {
		return self.next(count, false, false);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of alpha-numeric characters as indicated by the arguments.
	/// </p>
	/// @param count   the length of random string to create.
	/// @param letters if {@code true}, generated string may include alphabetic characters.
	/// @param numbers if {@code true}, generated string may include numeric characters.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.16.0
	pub fn next(&self, count: i32, letters: bool, numbers: bool) -> java::lang::String {
		return self.next(count, 0, 0, letters, numbers);
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters specified.
	/// </p>
	/// @param count the length of random string to create.
	/// @param chars the character array containing the set of characters to use, may be null.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.16.0
	pub fn next(&self, count: i32, chars: &[u16]) -> java::lang::String {
		if chars == null {
			return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::random(count, 0, 0, false, false, null, &self.random())?;
		}
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::random(count, 0, chars.length, false, false, chars, &self.random())?;
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of alpha-numeric characters as indicated by the arguments.
	/// </p>
	/// @param count   the length of random string to create.
	/// @param start   the position in set of chars to start at.
	/// @param end     the position in set of chars to end before.
	/// @param letters if {@code true}, generated string may include alphabetic characters.
	/// @param numbers if {@code true}, generated string may include numeric characters.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.16.0
	pub fn next(&self, count: i32, start: i32, end: i32, letters: bool, numbers: bool) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::random(count, start, end, letters, numbers, null, &self.random())?;
	}

	/// Creates a random string based on a variety of options, using default source of randomness.
	/// <p>
	/// This method has exactly the same semantics as {@link #random(int,int,int,boolean,boolean,char[],Random)}, but
	/// instead of using an externally supplied source of randomness, it uses the internal static {@link Random}
	/// instance.
	/// </p>
	/// @param count   the length of random string to create.
	/// @param start   the position in set of chars to start at.
	/// @param end     the position in set of chars to end before.
	/// @param letters if {@code true}, generated string may include alphabetic characters.
	/// @param numbers if {@code true}, generated string may include numeric characters.
	/// @param chars   the set of chars to choose randoms from. If {@code null}, then it will use the set of all chars.
	/// @return the random string.
	/// @throws ArrayIndexOutOfBoundsException if there are not {@code (end - start) + 1} characters in the set array.
	/// @throws IllegalArgumentException       if {@code count} &lt; 0.
	pub fn next(&self, count: i32, start: i32, end: i32, letters: bool, numbers: bool, chars: &[u16]) -> java::lang::String {
		return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::random(count, start, end, letters, numbers, chars, &self.random())?;
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters specified by the string, must not be empty. If null, the set
	/// of all characters is used.
	/// </p>
	/// @param count the length of random string to create.
	/// @param chars the String containing the set of characters to use, may be null, but must not be empty.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0 or the string is empty.
	/// @since 3.16.0
	pub fn next(&self, count: i32, chars: &java::lang::String) -> java::lang::String {
		if chars == null {
			return crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils::random(count, 0, 0, false, false, null, &self.random())?;
		}
		return self.next(count, &chars.toCharArray())?;
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	pub fn next_alphabetic(&self, count: i32) -> java::lang::String {
		return self.next(count, true, false);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z).
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	pub fn next_alphabetic(&self, min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return self.next_alphabetic(&self.random_utils().random_int(min_length_inclusive, max_length_exclusive));
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z) and the digits 0-9.
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	pub fn next_alphanumeric(&self, count: i32) -> java::lang::String {
		return self.next(count, true, true);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of Latin alphabetic characters (a-z, A-Z) and the digits 0-9.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	pub fn next_alphanumeric(&self, min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return self.next_alphanumeric(&self.random_utils().random_int(min_length_inclusive, max_length_exclusive));
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters whose ASCII value is between {@code 32} and {@code 126}
	/// (inclusive).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	pub fn next_ascii(&self, count: i32) -> java::lang::String {
		return self.next(count, 32, 127, false, false)?;
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of characters whose ASCII value is between {@code 32} and {@code 126}
	/// (inclusive).
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	pub fn next_ascii(&self, min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return self.next_ascii(&self.random_utils().random_int(min_length_inclusive, max_length_exclusive))?;
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters which match the POSIX [:graph:] regular expression character
	/// class. This class contains all visible ASCII characters (i.e. anything except spaces and control characters).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.5
	pub fn next_graph(&self, count: i32) -> java::lang::String {
		return self.next(count, 33, 126, false, false)?;
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of \p{Graph} characters.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	pub fn next_graph(&self, min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return self.next_graph(&self.random_utils().random_int(min_length_inclusive, max_length_exclusive))?;
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of numeric characters.
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	pub fn next_numeric(&self, count: i32) -> java::lang::String {
		return self.next(count, false, true);
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of \p{Digit} characters.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.5
	pub fn next_numeric(&self, min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return self.next_numeric(&self.random_utils().random_int(min_length_inclusive, max_length_exclusive));
	}

	/// Creates a random string whose length is the number of characters specified.
	/// <p>
	/// Characters will be chosen from the set of characters which match the POSIX [:print:] regular expression character
	/// class. This class includes all visible ASCII characters and spaces (i.e. anything except control characters).
	/// </p>
	/// @param count the length of random string to create.
	/// @return the random string.
	/// @throws IllegalArgumentException if {@code count} &lt; 0.
	/// @since 3.5
	/// @since 3.16.0
	pub fn next_print(&self, count: i32) -> java::lang::String {
		return self.next(count, 32, 126, false, false)?;
	}

	/// Creates a random string whose length is between the inclusive minimum and the exclusive maximum.
	/// <p>
	/// Characters will be chosen from the set of \p{Print} characters.
	/// </p>
	/// @param minLengthInclusive the inclusive minimum length of the string to generate.
	/// @param maxLengthExclusive the exclusive maximum length of the string to generate.
	/// @return the random string.
	/// @since 3.16.0
	pub fn next_print(&self, min_length_inclusive: i32, max_length_exclusive: i32) -> java::lang::String {
		return self.next_print(&self.random_utils().random_int(min_length_inclusive, max_length_exclusive))?;
	}

	/// Gets the Random.
	/// @return the Random.
	fn random(&self) -> java::util::Random {
		return self.random_utils().random();
	}

	/// Gets the RandomUtils.
	/// @return the RandomUtils.
	fn random_utils(&self) -> crate::org::apache::commons::lang3::random_utils::RandomUtils {
		return self.random.get();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "RandomStringUtils [random=" + self.random() + "]";
	}
}

static SECURE_SUPPLIER: java::util::function::Supplier = RandomUtils::secure;

static INSECURE: crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils = RandomStringUtils::new(RandomUtils::insecure);

static SECURE: crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils = RandomStringUtils::new(crate::org::apache::commons::lang3::random_string_utils::SECURE_SUPPLIER);

static SECURE_STRONG: crate::org::apache::commons::lang3::random_string_utils::RandomStringUtils = RandomStringUtils::new(RandomUtils::secureStrong);

static ALPHANUMERICAL_CHARS: &[u16] = &['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];