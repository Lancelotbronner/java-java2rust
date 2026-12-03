use java::security::NoSuchAlgorithmException;
use java::security::SecureRandom;
use java::security::Security;
use java::util::Random;
use java::util::concurrent::ThreadLocalRandom;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::exception::unchecked_exception::UncheckedException;

/// Supplements the standard {@link Random} class.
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
/// Please note that the Apache Commons project provides a component dedicated to pseudo-random number generation, namely
/// <a href="https://commons.apache.org/proper/commons-rng/">Commons RNG</a>, that may be a better choice for applications with more stringent requirements
/// (performance and/or correctness).
/// </p>
/// @see #secure()
/// @see #secureStrong()
/// @see #insecure()
/// @see SecureRandom#SecureRandom()
/// @see SecureRandom#getInstanceStrong()
/// @see ThreadLocalRandom#current()
/// @see RandomStringUtils
/// @since 3.3
pub struct RandomUtils {
	random: java::util::function::Supplier,
}

impl RandomUtils {
	/// Gets the singleton instance based on {@link ThreadLocalRandom#current()}; <b>which is not cryptographically
	/// secure</b>; use {@link #secure()} to use an algorithms/providers specified in the
	/// {@code securerandom.strongAlgorithms} {@link Security} property.
	/// <p>
	/// The method {@link ThreadLocalRandom#current()} is called on-demand.
	/// </p>
	/// @return the singleton instance based on {@link ThreadLocalRandom#current()}.
	/// @see ThreadLocalRandom#current()
	/// @see #secure()
	/// @since 3.17.0
	pub fn insecure() -> crate::org::apache::commons::lang3::random_utils::RandomUtils {
		return crate::org::apache::commons::lang3::random_utils::INSECURE;
	}

	/// Generates a random boolean value.
	/// @return the random boolean.
	/// @since 3.5
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_boolean() -> bool {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_boolean();
	}

	/// Generates an array of random bytes.
	/// @param count the size of the returned array.
	/// @return the random byte array.
	/// @throws IllegalArgumentException if {@code count} is negative.
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_bytes(count: i32) -> &[i8] {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_bytes(count);
	}

	/// Generates a random double between 0 (inclusive) and Double.MAX_VALUE (exclusive).
	/// @return the random double.
	/// @see #nextDouble(double, double)
	/// @since 3.5
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_double() -> f64 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_double();
	}

	/// Generates a random double within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random double.
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_double(start_inclusive: f64, end_exclusive: f64) -> f64 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_double(start_inclusive, end_exclusive);
	}

	/// Generates a random float between 0 (inclusive) and Float.MAX_VALUE (exclusive).
	/// @return the random float.
	/// @see #nextFloat(float, float)
	/// @since 3.5
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_float() -> f32 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_float();
	}

	/// Generates a random float within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random float
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_float(start_inclusive: f32, end_exclusive: f32) -> f32 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_float(start_inclusive, end_exclusive);
	}

	/// Generates a random int between 0 (inclusive) and Integer.MAX_VALUE (exclusive).
	/// @return the random integer.
	/// @see #nextInt(int, int)
	/// @since 3.5
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_int() -> i32 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_int();
	}

	/// Generates a random integer within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random integer.
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_int(start_inclusive: i32, end_exclusive: i32) -> i32 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_int(start_inclusive, end_exclusive);
	}

	/// Generates a random long between 0 (inclusive) and Long.MAX_VALUE (exclusive).
	/// @return the random long.
	/// @see #nextLong(long, long)
	/// @since 3.5
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_long() -> i64 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_long();
	}

	/// Generates a random long within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random long.
	/// @deprecated Use {@link #secure()}, {@link #secureStrong()}, or {@link #insecure()}.
	pub fn next_long(start_inclusive: i64, end_exclusive: i64) -> i64 {
		return crate::org::apache::commons::lang3::random_utils::RandomUtils::secure().random_long(start_inclusive, end_exclusive);
	}

	/// Gets the singleton instance based on {@link SecureRandom#SecureRandom()} which uses an algorithms/providers
	/// specified in the {@code securerandom.strongAlgorithms} {@link Security} property.
	/// <p>
	/// The method {@link SecureRandom#SecureRandom()} is called on-demand.
	/// </p>
	/// @return the singleton instance based on {@link SecureRandom#SecureRandom()}.
	/// @see SecureRandom#SecureRandom()
	/// @since 3.16.0
	pub fn secure() -> crate::org::apache::commons::lang3::random_utils::RandomUtils {
		return crate::org::apache::commons::lang3::random_utils::SECURE;
	}

	fn secure_random() -> java::security::SecureRandom {
		return crate::org::apache::commons::lang3::random_utils::SECURE_RANDOM_STRONG.get();
	}

	/// Gets the singleton instance based on {@link SecureRandom#getInstanceStrong()} which uses an algorithms/providers
	/// specified in the {@code securerandom.strongAlgorithms} {@link Security} property.
	/// <p>
	/// The method {@link SecureRandom#getInstanceStrong()} is called on-demand.
	/// </p>
	/// @return the singleton instance based on {@link SecureRandom#getInstanceStrong()}.
	/// @see SecureRandom#getInstanceStrong()
	/// @since 3.17.0
	pub fn secure_strong() -> crate::org::apache::commons::lang3::random_utils::RandomUtils {
		return crate::org::apache::commons::lang3::random_utils::SECURE_STRONG;
	}

	pub fn new() -> crate::org::apache::commons::lang3::random_utils::RandomUtils {
		let mut self_ = RandomUtils::new(crate::org::apache::commons::lang3::random_utils::SECURE_STRONG_SUPPLIER);
		self_
	}

	fn new(random: &java::util::function::Supplier) -> crate::org::apache::commons::lang3::random_utils::RandomUtils {
		let mut self_ = RandomUtils {
			random: null,
		};

		self_.random = random;
		self_
	}

	fn random(&self) -> java::util::Random {
		return self.random.get();
	}

	/// Generates a random boolean value.
	/// @return the random boolean.
	/// @since 3.16.0
	pub fn random_boolean(&self) -> bool {
		return self.random().nextBoolean();
	}

	/// Generates an array of random bytes.
	/// @param count the size of the returned array.
	/// @return the random byte array.
	/// @throws IllegalArgumentException if {@code count} is negative
	/// @since 3.16.0
	pub fn random_bytes(&self, count: i32) -> &[i8] {
		Validate::is_true(count >= 0, "Count cannot be negative.")?;
		/* final */ let result: [i8; count] = [0; count];
		self.random().nextBytes(result);
		return result;
	}

	/// Generates a random double between 0 (inclusive) and Double.MAX_VALUE (exclusive).
	/// @return the random double.
	/// @see #randomDouble(double, double)
	/// @since 3.16.0
	pub fn random_double(&self) -> f64 {
		return self.random_double(0, Double::MAX_VALUE);
	}

	/// Generates a random double within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random double
	/// @since 3.16.0
	pub fn random_double(&self, start_inclusive: f64, end_exclusive: f64) -> f64 {
		Validate::is_true(end_exclusive >= start_inclusive, "Start value must be smaller or equal to end value.")?;
		Validate::is_true(start_inclusive >= 0, "Both range values must be non-negative.")?;
		if start_inclusive == end_exclusive {
			return start_inclusive;
		}
		return start_inclusive + (end_exclusive - start_inclusive) * self.random().nextDouble();
	}

	/// Generates a random float between 0 (inclusive) and Float.MAX_VALUE (exclusive).
	/// @return the random float.
	/// @see #randomFloat(float, float)
	/// @since 3.16.0
	pub fn random_float(&self) -> f32 {
		return self.random_float(0, Float::MAX_VALUE);
	}

	/// Generates a random float within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random float.
	pub fn random_float(&self, start_inclusive: f32, end_exclusive: f32) -> f32 {
		Validate::is_true(end_exclusive >= start_inclusive, "Start value must be smaller or equal to end value.")?;
		Validate::is_true(start_inclusive >= 0, "Both range values must be non-negative.")?;
		if start_inclusive == end_exclusive {
			return start_inclusive;
		}
		return start_inclusive + (end_exclusive - start_inclusive) * self.random().nextFloat();
	}

	/// Generates a random int between 0 (inclusive) and Integer.MAX_VALUE (exclusive).
	/// @return the random integer.
	/// @see #randomInt(int, int)
	/// @since 3.16.0
	pub fn random_int(&self) -> i32 {
		return self.random_int(0, Integer::MAX_VALUE);
	}

	/// Generates a random integer within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random integer.
	/// @since 3.16.0
	pub fn random_int(&self, start_inclusive: i32, end_exclusive: i32) -> i32 {
		Validate::is_true(end_exclusive >= start_inclusive, "Start value must be smaller or equal to end value.")?;
		Validate::is_true(start_inclusive >= 0, "Both range values must be non-negative.")?;
		if start_inclusive == end_exclusive {
			return start_inclusive;
		}
		return start_inclusive + self.random().nextInt(end_exclusive - start_inclusive);
	}

	/// Generates a random long between 0 (inclusive) and Long.MAX_VALUE (exclusive).
	/// @return the random long.
	/// @see #randomLong(long, long)
	/// @since 3.16.0
	pub fn random_long(&self) -> i64 {
		return self.random_long(Long::MAX_VALUE);
	}

	/// Generates a {@code long} value between 0 (inclusive) and the specified value (exclusive).
	/// @param n Bound on the random number to be returned. Must be positive.
	/// @return a random {@code long} value between 0 (inclusive) and {@code n} (exclusive).
	fn random_long(&self, n: i64) -> i64 {
		// Extracted from o.a.c.rng.core.BaseProvider.nextLong(long)
		let mut bits: i64;
		let mut val: i64;
		loop {
			bits = self.random().nextLong() /* unsigned */ >> 1;
			val = bits % n;
			if !(bits - val + n - 1 < 0) {
				break;
			}
		}
		return val;
	}

	/// Generates a random long within the specified range.
	/// @param startInclusive the smallest value that can be returned, must be non-negative.
	/// @param endExclusive   the upper bound (not included).
	/// @throws IllegalArgumentException if {@code startInclusive > endExclusive} or if {@code startInclusive} is negative.
	/// @return the random long.
	/// @since 3.16.0
	pub fn random_long(&self, start_inclusive: i64, end_exclusive: i64) -> i64 {
		Validate::is_true(end_exclusive >= start_inclusive, "Start value must be smaller or equal to end value.")?;
		Validate::is_true(start_inclusive >= 0, "Both range values must be non-negative.")?;
		if start_inclusive == end_exclusive {
			return start_inclusive;
		}
		return start_inclusive + self.random_long(end_exclusive - start_inclusive);
	}

	pub fn to_string(&self) -> java::lang::String {
		return "RandomUtils [random=" + self.random() + "]";
	}
}

static INSECURE: crate::org::apache::commons::lang3::random_utils::RandomUtils = RandomUtils::new(ThreadLocalRandom::current);

static SECURE: crate::org::apache::commons::lang3::random_utils::RandomUtils = RandomUtils::new(SecureRandom::new);

static SECURE_STRONG_SUPPLIER: java::util::function::Supplier = || crate::org::apache::commons::lang3::random_utils::SECURE_RANDOM_STRONG.get();

static SECURE_STRONG: crate::org::apache::commons::lang3::random_utils::RandomUtils = RandomUtils::new(crate::org::apache::commons::lang3::random_utils::SECURE_STRONG_SUPPLIER);

static SECURE_RANDOM_STRONG: java::lang::ThreadLocal = ThreadLocal::withInitial(|| {
	let r0 = 'try0: {
		return SecureRandom::getInstanceStrong();
		break 'try0 Ok(());
	};
	match r0 {
		Err(e) if java::lang::instance_of::<NoSuchAlgorithmException>(e) => {
			break 'try0 Err(UncheckedException::new(e));
		},
		Err(_) => (),
		Ok(_) => {
			return SecureRandom::getInstanceStrong();
		}
	}
});