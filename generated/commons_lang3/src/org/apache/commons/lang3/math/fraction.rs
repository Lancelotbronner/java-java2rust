use java::io::Serializable;
use java::math::BigInteger;
use java::util::Objects;

/// {@link Fraction} is a {@link Number} implementation that stores fractions accurately.
/// <p>
/// This class is immutable, and interoperable with most methods that accept a {@link Number}.
/// </p>
/// <p>
/// Note that this class is intended for common use cases, it is <em>int</em> based and thus suffers from various overflow issues. For a BigInteger based
/// equivalent, please see the Commons Math BigFraction class.
/// </p>
/// @since 2.0
pub struct Fraction {
	base: java::lang::Number,
	numerator: i32,
	denominator: i32,
	hash_code: i32,
	to_string: java::lang::String,
	to_proper_string: java::lang::String,
}

impl Fraction {
	const serialVersionUID: i64 = 65382027393090;

	/// Adds two integers, checking for overflow.
	/// @param x an addend
	/// @param y an addend
	/// @return the sum {@code x+y}
	/// @throws ArithmeticException if the result cannot be represented as
	/// an int
	fn add_and_check(x: i32, y: i32) -> i32 {
		/* final */ let s: i64 = x as i64 + y as i64;
		if s < Integer::MIN_VALUE || s > Integer::MAX_VALUE {
			return Err(ArithmeticException::new("overflow: add"));
		}
		return s as i32;
	}

	/// Creates a {@link Fraction} instance from a {@code double} value.
	/// <p>
	/// This method uses the <a href="https://web.archive.org/web/20210516065058/http%3A//archives.math.utk.edu/articles/atuyl/confrac/"> continued fraction
	/// algorithm</a>, computing a maximum of 25 convergents and bounding the denominator by 10,000.
	/// </p>
	/// @param value the double value to convert
	/// @return a new fraction instance that is close to the value
	/// @throws ArithmeticException if {@code |value| &gt; Integer.MAX_VALUE} or {@code value = NaN}
	/// @throws ArithmeticException if the calculated denominator is {@code zero}
	/// @throws ArithmeticException if the algorithm does not converge
	pub fn get_fraction(mut value: f64) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		/* final */ let sign: i32 = if value < 0 { -1 } else { 1 };
		value = Math::abs(value);
		if value > Integer::MAX_VALUE || Double::isNaN(value) {
			return Err(ArithmeticException::new("The value must not be greater than Integer.MAX_VALUE or NaN"));
		}
		/* final */ let whole_number: i32 = value as i32;
		value -= whole_number;
		// the pre-previous
		let mut numer0: i32 = 0;
		// the pre-previous
		let mut denom0: i32 = 1;
		// the previous
		let mut numer1: i32 = 1;
		// the previous
		let mut denom1: i32 = 0;
		// the current, setup in calculation
		let mut numer2: i32;
		// the current, setup in calculation
		let mut denom2: i32;
		let mut a1: i32 = value as i32;
		let mut a2: i32;
		let mut x1: f64 = 1;
		let mut x2: f64;
		let mut y1: f64 = value - a1;
		let mut y2: f64;
		let mut delta1: f64;
		let mut delta2: f64 = Double::MAX_VALUE;
		let mut fraction: f64;
		let mut i: i32 = 1;
		loop {
			delta1 = delta2;
			a2 = (x1 / y1) as i32;
			x2 = y1;
			y2 = x1 - a2 * y1;
			numer2 = a1 * numer1 + numer0;
			denom2 = a1 * denom1 + denom0;
			fraction = numer2 as f64 / denom2 as f64;
			delta2 = Math::abs(value - fraction);
			a1 = a2;
			x1 = x2;
			y1 = y2;
			numer0 = numer1;
			denom0 = denom1;
			numer1 = numer2;
			denom1 = denom2;
			i += 1;
			if !(delta1 > delta2 && denom2 <= 10000 && denom2 > 0 && i < 25) {
				break;
			}
		}
		if i == 25 {
			return Err(ArithmeticException::new("Unable to convert double to fraction"));
		}
		return crate::org::apache::commons::lang3::math::fraction::Fraction::get_reduced_fraction((numer0 + whole_number * denom0) * sign, denom0)?;
	}

	/// Creates a {@link Fraction} instance with the 2 parts of a fraction Y/Z.
	/// <p>
	/// Any negative signs are resolved to be on the numerator.
	/// </p>
	/// @param numerator   the numerator, for example the three in 'three sevenths'
	/// @param denominator the denominator, for example the seven in 'three sevenths'
	/// @return a new fraction instance
	/// @throws ArithmeticException if the denominator is {@code zero} or the denominator is {@code negative} and the numerator is {@code Integer#MIN_VALUE}
	pub fn get_fraction(mut numerator: i32, mut denominator: i32) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		if denominator == 0 {
			return Err(ArithmeticException::new("The denominator must not be zero"));
		}
		if denominator < 0 {
			if numerator == Integer::MIN_VALUE || denominator == Integer::MIN_VALUE {
				return Err(ArithmeticException::new("overflow: can't negate"));
			}
			numerator = -numerator;
			denominator = -denominator;
		}
		return Fraction::new(numerator, denominator);
	}

	/// Creates a {@link Fraction} instance with the 3 parts of a fraction X Y/Z.
	/// <p>
	/// The negative sign must be passed in on the whole number part.
	/// </p>
	/// @param whole       the whole number, for example the one in 'one and three sevenths'
	/// @param numerator   the numerator, for example the three in 'one and three sevenths'
	/// @param denominator the denominator, for example the seven in 'one and three sevenths'
	/// @return a new fraction instance
	/// @throws ArithmeticException if the denominator is {@code zero}
	/// @throws ArithmeticException if the denominator is negative
	/// @throws ArithmeticException if the numerator is negative
	/// @throws ArithmeticException if the resulting numerator exceeds {@code Integer.MAX_VALUE}
	pub fn get_fraction(whole: i32, numerator: i32, denominator: i32) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		if denominator == 0 {
			return Err(ArithmeticException::new("The denominator must not be zero"));
		}
		if denominator < 0 {
			return Err(ArithmeticException::new("The denominator must not be negative"));
		}
		if numerator < 0 {
			return Err(ArithmeticException::new("The numerator must not be negative"));
		}
		/* final */ let mut numerator_value: i64;
		if whole < 0 {
			numerator_value = whole * denominator as i64 - numerator;
		} else {
			numerator_value = whole * denominator as i64 + numerator;
		}
		if numerator_value < Integer::MIN_VALUE || numerator_value > Integer::MAX_VALUE {
			return Err(ArithmeticException::new("Numerator too large to represent as an Integer."));
		}
		return Fraction::new(numerator_value as i32, denominator);
	}

	/// Creates a Fraction from a {@link String}.
	/// <p>
	/// The formats accepted are:
	/// </p>
	/// <ol>
	/// <li>{@code double} String containing a dot</li>
	/// <li>'X Y/Z'</li>
	/// <li>'Y/Z'</li>
	/// <li>'X' (a simple whole number)</li>
	/// </ol>
	/// <p>
	/// and a .
	/// </p>
	/// @param str the string to parse, must not be {@code null}
	/// @return the new {@link Fraction} instance
	/// @throws NullPointerException  if the string is {@code null}
	/// @throws NumberFormatException if the number format is invalid
	pub fn get_fraction(str: &mut java::lang::String) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		Objects::requireNonNull(str, "str");
		// parse double format
		let mut pos: i32 = str.indexOf('.');
		if pos >= 0 {
			return crate::org::apache::commons::lang3::math::fraction::Fraction::get_fraction(&Double::parseDouble(str))?;
		}
		// parse X Y/Z format
		pos = str.indexOf(' ');
		if pos > 0 {
			/* final */ let whole: i32 = Integer::parseInt(&str.substring(0, pos));
			str = str.substring(pos + 1);
			pos = str.indexOf('/');
			if pos < 0 {
				return Err(NumberFormatException::new("The fraction could not be parsed as the format X Y/Z"));
			}
			/* final */ let numer: i32 = Integer::parseInt(&str.substring(0, pos));
			/* final */ let denom: i32 = Integer::parseInt(&str.substring(pos + 1));
			return crate::org::apache::commons::lang3::math::fraction::Fraction::get_fraction(whole, numer, denom)?;
		}
		// parse Y/Z format
		pos = str.indexOf('/');
		if pos < 0 {
			// simple whole number
			return crate::org::apache::commons::lang3::math::fraction::Fraction::get_fraction(&Integer::parseInt(str), 1)?;
		}
		/* final */ let numer: i32 = Integer::parseInt(&str.substring(0, pos));
		/* final */ let denom: i32 = Integer::parseInt(&str.substring(pos + 1));
		return crate::org::apache::commons::lang3::math::fraction::Fraction::get_fraction(numer, denom)?;
	}

	/// Creates a reduced {@link Fraction} instance with the 2 parts of a fraction Y/Z.
	/// <p>
	/// For example, if the input parameters represent 2/4, then the created fraction will be 1/2.
	/// </p>
	/// <p>
	/// Any negative signs are resolved to be on the numerator.
	/// </p>
	/// @param numerator   the numerator, for example the three in 'three sevenths'
	/// @param denominator the denominator, for example the seven in 'three sevenths'
	/// @return a new fraction instance, with the numerator and denominator reduced
	/// @throws ArithmeticException if the denominator is {@code zero}
	pub fn get_reduced_fraction(mut numerator: i32, mut denominator: i32) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		if denominator == 0 {
			return Err(ArithmeticException::new("The denominator must not be zero"));
		}
		if numerator == 0 {
			// normalize zero.
			return crate::org::apache::commons::lang3::math::fraction::ZERO;
		}
		// allow 2^k/-2^31 as a valid fraction (where k>0)
		if denominator == Integer::MIN_VALUE && (numerator & 1) == 0 {
			numerator /= 2;
			denominator /= 2;
		}
		if denominator < 0 {
			if numerator == Integer::MIN_VALUE || denominator == Integer::MIN_VALUE {
				return Err(ArithmeticException::new("overflow: can't negate"));
			}
			numerator = -numerator;
			denominator = -denominator;
		}
		// simplify fraction.
		/* final */ let gcd: i32 = crate::org::apache::commons::lang3::math::fraction::Fraction::greatest_common_divisor(numerator, denominator)?;
		numerator /= gcd;
		denominator /= gcd;
		return Fraction::new(numerator, denominator);
	}

	/// Gets the greatest common divisor of the absolute value of
	/// two numbers, using the "binary gcd" method which avoids
	/// division and modulo operations.  See Knuth 4.5.2 algorithm B.
	/// This algorithm is due to Josef Stein (1961).
	/// @param u  a non-zero number
	/// @param v  a non-zero number
	/// @return the greatest common divisor, never zero
	fn greatest_common_divisor(mut u: i32, mut v: i32) -> i32 {
		// From Commons Math:
		if u == 0 || v == 0 {
			if u == Integer::MIN_VALUE || v == Integer::MIN_VALUE {
				return Err(ArithmeticException::new("overflow: gcd is 2^31"));
			}
			return Math::abs(u) + Math::abs(v);
		}
		// if either operand is abs 1, return 1:
		if Math::abs(u) == 1 || Math::abs(v) == 1 {
			return 1;
		}
		// overflow)
		if u > 0 {
			u = -u;
		}
		// make u negative
		if v > 0 {
			v = -v;
		}
		// make v negative
		// B1. [Find power of 2]
		let mut k: i32 = 0;
		while (u & 1) == 0 && (v & 1) == 0 && k < 31 {
			// while u and v are both even...
			u /= 2;
			v /= 2;
			// cast out twos.
			k += 1;
		}
		if k == 31 {
			return Err(ArithmeticException::new("overflow: gcd is 2^31"));
		}
		// B2. Initialize: u and v have been divided by 2^k and at least
		// one is odd.
		let mut t: i32 = if (u & 1) == 1 { v } else { -(u / 2) };
		// t positive: u was even, v is odd (t replaces u)
		loop {
			// B4/B3: cast out twos from t.
			while (t & 1) == 0 {
				// while t is even.
				// cast out twos
				t /= 2;
			}
			// B5 [reset max(u,v)]
			if t > 0 {
				u = -t;
			} else {
				v = t;
			}
			// B6/B3. at this point both u and v should be odd.
			t = (v - u) / 2;
			if !(t != 0) {
				break;
			}
		}
		// gcd is u*2^k
		return -u * (1 << k);
	}

	/// Multiplies two integers, checking for overflow.
	/// @param x a factor
	/// @param y a factor
	/// @return the product {@code x*y}
	/// @throws ArithmeticException if the result cannot be represented as
	/// an int
	fn mul_and_check(x: i32, y: i32) -> i32 {
		/* final */ let m: i64 = x as i64 * y as i64;
		if m < Integer::MIN_VALUE || m > Integer::MAX_VALUE {
			return Err(ArithmeticException::new("overflow: mul"));
		}
		return m as i32;
	}

	/// Multiplies two non-negative integers, checking for overflow.
	/// @param x a non-negative factor
	/// @param y a non-negative factor
	/// @return the product {@code x*y}
	/// @throws ArithmeticException if the result cannot be represented as
	/// an int
	fn mul_pos_and_check(x: i32, y: i32) -> i32 {
		/*  assert x>=0 && y>=0; */ 
		/* final */ let m: i64 = x as i64 * y as i64;
		if m > Integer::MAX_VALUE {
			return Err(ArithmeticException::new("overflow: mulPos"));
		}
		return m as i32;
	}

	/// Subtracts two integers, checking for overflow.
	/// @param x the minuend
	/// @param y the subtrahend
	/// @return the difference {@code x-y}
	/// @throws ArithmeticException if the result cannot be represented as
	/// an int
	fn sub_and_check(x: i32, y: i32) -> i32 {
		/* final */ let s: i64 = x as i64 - y as i64;
		if s < Integer::MIN_VALUE || s > Integer::MAX_VALUE {
			return Err(ArithmeticException::new("overflow: add"));
		}
		return s as i32;
	}

	fn new(numerator: i32, denominator: i32) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		let mut self_ = Fraction {
			base: java::lang::Number::new(),
			numerator: 0,
			denominator: 0,
			hash_code: 0,
			to_string: null,
			to_proper_string: null,
		};

		self_.numerator = numerator;
		self_.denominator = denominator;
		self_
	}

	/// Gets a fraction that is the positive equivalent of this one.
	/// <p>
	/// More precisely: {@code (fraction &gt;= 0 ? this : -fraction)}
	/// </p>
	/// <p>
	/// The returned fraction is not reduced.
	/// </p>
	/// @return {@code this} if it is positive, or a new positive fraction instance with the opposite signed numerator
	pub fn abs(&self) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		if self.numerator >= 0 {
			return self;
		}
		return self.negate()?;
	}

	/// Adds the value of this fraction to another, returning the result in reduced form.
	/// The algorithm follows Knuth, 4.5.1.
	/// @param fraction  the fraction to add, must not be {@code null}
	/// @return a {@link Fraction} instance with the resulting values
	/// @throws NullPointerException if the fraction is {@code null}
	/// @throws ArithmeticException if the resulting numerator or denominator exceeds
	/// {@code Integer.MAX_VALUE}
	pub fn add(&self, fraction: &crate::org::apache::commons::lang3::math::fraction::Fraction) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		return self.add_sub(fraction, true)?;
	}

	/// Implements add and subtract using the algorithm described in <a href="https://www-cs-faculty.stanford.edu/~knuth/taocp.html">
	/// The Art of Computer Programming (TAOCP)</a> 4.5.1 by Donald Knuth.
	/// @param fraction the fraction to subtract, must not be {@code null}
	/// @param isAdd true to add, false to subtract
	/// @return a {@link Fraction} instance with the resulting values
	/// @throws IllegalArgumentException if the fraction is {@code null}
	/// @throws ArithmeticException if the resulting numerator or denominator
	/// cannot be represented in an {@code int}.
	fn add_sub(&self, fraction: &crate::org::apache::commons::lang3::math::fraction::Fraction, is_add: bool) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		Objects::requireNonNull(fraction, "fraction");
		// zero is identity for addition.
		if self.numerator == 0 {
			return if is_add { fraction } else { fraction.negate()? };
		}
		if fraction.numerator == 0 {
			return self;
		}
		// if denominators are randomly distributed, d1 will be 1 about 61%
		// of the time.
		/* final */ let d1: i32 = crate::org::apache::commons::lang3::math::fraction::Fraction::greatest_common_divisor(self.denominator, fraction.denominator)?;
		if d1 == 1 {
			// result is ((u*v' +/- u'v) / u'v')
			/* final */ let uvp: i32 = crate::org::apache::commons::lang3::math::fraction::Fraction::mul_and_check(self.numerator, fraction.denominator)?;
			/* final */ let upv: i32 = crate::org::apache::commons::lang3::math::fraction::Fraction::mul_and_check(fraction.numerator, self.denominator)?;
			return Fraction::new(if is_add { crate::org::apache::commons::lang3::math::fraction::Fraction::add_and_check(uvp, upv)? } else { crate::org::apache::commons::lang3::math::fraction::Fraction::sub_and_check(uvp, upv)? }, &crate::org::apache::commons::lang3::math::fraction::Fraction::mul_pos_and_check(self.denominator, fraction.denominator)?);
		}
		// the quantity 't' requires 65 bits of precision; see knuth 4.5.1
		// exercise 7. we're going to use a BigInteger.
		// t = u(v'/d1) +/- v(u'/d1)
		/* final */ let uvp: BigInteger = BigInteger::valueOf(self.numerator).multiply(&BigInteger::valueOf(fraction.denominator / d1));
		/* final */ let upv: BigInteger = BigInteger::valueOf(fraction.numerator).multiply(&BigInteger::valueOf(self.denominator / d1));
		/* final */ let t: BigInteger = if is_add { uvp.add(upv) } else { uvp.subtract(upv) };
		// but d2 doesn't need extra precision because
		// d2 = gcd(t,d1) = gcd(t mod d1, d1)
		/* final */ let tmodd1: i32 = t.mod(&BigInteger::valueOf(d1)).intValue();
		/* final */ let d2: i32 = if tmodd1 == 0 { d1 } else { crate::org::apache::commons::lang3::math::fraction::Fraction::greatest_common_divisor(tmodd1, d1)? };
		// result is (t/d2) / (u'/d1)(v'/d2)
		/* final */ let w: BigInteger = t.divide(&BigInteger::valueOf(d2));
		if w.bitLength() > 31 {
			return Err(ArithmeticException::new("overflow: numerator too large after multiply"));
		}
		return Fraction::new(&w.intValue(), &crate::org::apache::commons::lang3::math::fraction::Fraction::mul_pos_and_check(self.denominator / d1, fraction.denominator / d2)?);
	}

	/// Compares this object to another based on size.
	/// <p>
	/// Note: this class has a natural ordering that is inconsistent with equals, because, for example, equals treats 1/2 and 2/4 as different, whereas compareTo
	/// treats them as equal.
	/// </p>
	/// @param other the object to compare to
	/// @return -1 if this is less, 0 if equal, +1 if greater
	/// @throws ClassCastException   if the object is not a {@link Fraction}
	/// @throws NullPointerException if the object is {@code null}
	pub fn compare_to(&self, other: &crate::org::apache::commons::lang3::math::fraction::Fraction) -> i32 {
		if self == other {
			return 0;
		}
		if self.numerator == other.numerator && self.denominator == other.denominator {
			return 0;
		}
		// otherwise see which is less
		/* final */ let first: i64 = self.numerator as i64 * other.denominator as i64;
		/* final */ let second: i64 = other.numerator as i64 * self.denominator as i64;
		return Long::compare(first, second);
	}

	/// Divide the value of this fraction by another.
	/// @param fraction  the fraction to divide by, must not be {@code null}
	/// @return a {@link Fraction} instance with the resulting values
	/// @throws NullPointerException if the fraction is {@code null}
	/// @throws ArithmeticException if the fraction to divide by is zero
	/// @throws ArithmeticException if the resulting numerator or denominator exceeds
	/// {@code Integer.MAX_VALUE}
	pub fn divide_by(&self, fraction: &crate::org::apache::commons::lang3::math::fraction::Fraction) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		Objects::requireNonNull(fraction, "fraction");
		if fraction.numerator == 0 {
			return Err(ArithmeticException::new("The fraction to divide by must not be zero"));
		}
		return self.multiply_by(&fraction.invert()?);
	}

	/// Gets the fraction as a {@code double}. This calculates the fraction
	/// as the numerator divided by denominator.
	/// @return the fraction as a {@code double}
	pub fn double_value(&self) -> f64 {
		return self.numerator as f64 / self.denominator as f64;
	}

	/// Compares this fraction to another object to test if they are equal.
	/// <p>
	/// To be equal, both values must be equal. Thus 2/4 is not equal to 1/2.
	/// </p>
	/// @param obj the reference object with which to compare
	/// @return {@code true} if this object is equal
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if !(java::lang::instance_of::<Fraction>(obj)) {
			return false;
		}
		/* final */ let other: Fraction = obj as Fraction;
		return self.get_numerator() == other.get_numerator() && self.get_denominator() == other.get_denominator();
	}

	/// Gets the fraction as a {@code float}. This calculates the fraction
	/// as the numerator divided by denominator.
	/// @return the fraction as a {@code float}
	pub fn float_value(&self) -> f32 {
		return self.numerator as f32 / self.denominator as f32;
	}

	/// Gets the denominator part of the fraction.
	/// @return the denominator fraction part
	pub fn get_denominator(&self) -> i32 {
		return self.denominator;
	}

	/// Gets the numerator part of the fraction.
	/// <p>
	/// This method may return a value greater than the denominator, an improper fraction, such as the seven in 7/4.
	/// </p>
	/// @return the numerator fraction part
	pub fn get_numerator(&self) -> i32 {
		return self.numerator;
	}

	/// Gets the proper numerator, always positive.
	/// <p>
	/// An improper fraction 7/4 can be resolved into a proper one, 1 3/4. This method returns the 3 from the proper fraction.
	/// </p>
	/// <p>
	/// If the fraction is negative such as -7/4, it can be resolved into -1 3/4, so this method returns the positive proper numerator, 3.
	/// </p>
	/// @return the numerator fraction part of a proper fraction, always positive
	pub fn get_proper_numerator(&self) -> i32 {
		return Math::abs(self.numerator % self.denominator);
	}

	/// Gets the proper whole part of the fraction.
	/// <p>
	/// An improper fraction 7/4 can be resolved into a proper one, 1 3/4. This method returns the 1 from the proper fraction.
	/// </p>
	/// <p>
	/// If the fraction is negative such as -7/4, it can be resolved into -1 3/4, so this method returns the positive whole part -1.
	/// </p>
	/// @return the whole fraction part of a proper fraction, that includes the sign
	pub fn get_proper_whole(&self) -> i32 {
		return self.numerator / self.denominator;
	}

	/// Gets a hashCode for the fraction.
	/// @return a hash code value for this object
	pub fn hash_code(&mut self) -> i32 {
		if self.hash_code == 0 {
			// hash code update should be atomic.
			self.hash_code = Objects::hash(self.denominator, self.numerator);
		}
		return self.hash_code;
	}

	/// Gets the fraction as an {@code int}. This returns the whole number
	/// part of the fraction.
	/// @return the whole number fraction part
	pub fn int_value(&self) -> i32 {
		return self.numerator / self.denominator;
	}

	/// Gets a fraction that is the inverse (1/fraction) of this one.
	/// <p>
	/// The returned fraction is not reduced.
	/// </p>
	/// @return a new fraction instance with the numerator and denominator inverted.
	/// @throws ArithmeticException if the fraction represents zero.
	pub fn invert(&self) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		if self.numerator == 0 {
			return Err(ArithmeticException::new("Unable to invert zero."));
		}
		if self.numerator == Integer::MIN_VALUE {
			return Err(ArithmeticException::new("overflow: can't negate numerator"));
		}
		if self.numerator < 0 {
			return Fraction::new(-self.denominator, -self.numerator);
		}
		return Fraction::new(self.denominator, self.numerator);
	}

	/// Gets the fraction as a {@code long}. This returns the whole number
	/// part of the fraction.
	/// @return the whole number fraction part
	pub fn long_value(&self) -> i64 {
		return self.numerator as i64 / self.denominator;
	}

	/// Multiplies the value of this fraction by another, returning the
	/// result in reduced form.
	/// @param fraction  the fraction to multiply by, must not be {@code null}
	/// @return a {@link Fraction} instance with the resulting values
	/// @throws NullPointerException if the fraction is {@code null}
	/// @throws ArithmeticException if the resulting numerator or denominator exceeds
	/// {@code Integer.MAX_VALUE}
	pub fn multiply_by(&self, fraction: &crate::org::apache::commons::lang3::math::fraction::Fraction) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		Objects::requireNonNull(fraction, "fraction");
		if self.numerator == 0 || fraction.numerator == 0 {
			return crate::org::apache::commons::lang3::math::fraction::ZERO;
		}
		// knuth 4.5.1
		// make sure we don't overflow unless the result *must* overflow.
		/* final */ let d1: i32 = crate::org::apache::commons::lang3::math::fraction::Fraction::greatest_common_divisor(self.numerator, fraction.denominator)?;
		/* final */ let d2: i32 = crate::org::apache::commons::lang3::math::fraction::Fraction::greatest_common_divisor(fraction.numerator, self.denominator)?;
		return crate::org::apache::commons::lang3::math::fraction::Fraction::get_reduced_fraction(&crate::org::apache::commons::lang3::math::fraction::Fraction::mul_and_check(self.numerator / d1, fraction.numerator / d2)?, &crate::org::apache::commons::lang3::math::fraction::Fraction::mul_pos_and_check(self.denominator / d2, fraction.denominator / d1)?)?;
	}

	/// Gets a fraction that is the negative (-fraction) of this one.
	/// <p>
	/// The returned fraction is not reduced.
	/// </p>
	/// @return a new fraction instance with the opposite signed numerator
	pub fn negate(&self) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		// the positive range is one smaller than the negative range of an int.
		if self.numerator == Integer::MIN_VALUE {
			return Err(ArithmeticException::new("overflow: too large to negate"));
		}
		return Fraction::new(-self.numerator, self.denominator);
	}

	/// Gets a fraction that is raised to the passed in power.
	/// <p>
	/// The returned fraction is in reduced form.
	/// </p>
	/// @param power the power to raise the fraction to
	/// @return {@code this} if the power is one, {@link #ONE} if the power is zero (even if the fraction equals ZERO) or a new fraction instance raised to the
	/// appropriate power
	/// @throws ArithmeticException if the resulting numerator or denominator exceeds {@code Integer.MAX_VALUE}
	pub fn pow(&self, power: i32) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		if power == 1 {
			return self;
		}
		if power == 0 {
			return crate::org::apache::commons::lang3::math::fraction::ONE;
		}
		if power < 0 {
			if power == Integer::MIN_VALUE {
				// MIN_VALUE can't be negated.
				return self.invert()?.pow(2)?.pow(-(power / 2))?;
			}
			return self.invert()?.pow(-power)?;
		}
		/* final */ let f: Fraction = self.multiply_by(self)?;
		if power % 2 == 0 {
			// if even...
			return f.pow(power / 2)?;
		}
		return f.pow(power / 2)?.multiply_by(self)?;
	}

	/// Reduce the fraction to the smallest values for the numerator and denominator, returning the result.
	/// <p>
	/// For example, if this fraction represents 2/4, then the result will be 1/2.
	/// </p>
	/// @return a new reduced fraction instance, or this if no simplification possible
	pub fn reduce(&self) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		if self.numerator == 0 {
			return if self.equals(crate::org::apache::commons::lang3::math::fraction::ZERO) { self } else { crate::org::apache::commons::lang3::math::fraction::ZERO };
		}
		/* final */ let gcd: i32 = crate::org::apache::commons::lang3::math::fraction::Fraction::greatest_common_divisor(&Math::abs(self.numerator), self.denominator)?;
		if gcd == 1 {
			return self;
		}
		return crate::org::apache::commons::lang3::math::fraction::Fraction::get_fraction(self.numerator / gcd, self.denominator / gcd)?;
	}

	/// Subtracts the value of another fraction from the value of this one,
	/// returning the result in reduced form.
	/// @param fraction  the fraction to subtract, must not be {@code null}
	/// @return a {@link Fraction} instance with the resulting values
	/// @throws NullPointerException if the fraction is {@code null}
	/// @throws ArithmeticException if the resulting numerator or denominator
	/// cannot be represented in an {@code int}.
	pub fn subtract(&self, fraction: &crate::org::apache::commons::lang3::math::fraction::Fraction) -> crate::org::apache::commons::lang3::math::fraction::Fraction {
		return self.add_sub(fraction, false)?;
	}

	/// Gets the fraction as a proper {@link String} in the format X Y/Z.
	/// <p>
	/// The format used in '<em>wholeNumber</em> <em>numerator</em>/<em>denominator</em>'. If the whole number is zero it will be omitted. If the numerator is
	/// zero, only the whole number is returned.
	/// </p>
	/// @return a {@link String} form of the fraction
	pub fn to_proper_string(&mut self) -> java::lang::String {
		if self.to_proper_string == null {
			if self.numerator == 0 {
				self.to_proper_string = "0";
			} else if self.numerator == self.denominator {
				self.to_proper_string = "1";
			} else if self.numerator == -1 * self.denominator {
				self.to_proper_string = "-1";
			} else if (if self.numerator > 0 { -self.numerator } else { self.numerator }) < -self.denominator {
				// note that we do the magnitude comparison test above with
				// NEGATIVE (not positive) numbers, since negative numbers
				// have a larger range. otherwise numerator == Integer.MIN_VALUE
				// is handled incorrectly.
				/* final */ let proper_numerator: i32 = self.get_proper_numerator();
				if proper_numerator == 0 {
					self.to_proper_string = Integer::toString(&self.get_proper_whole());
				} else {
					self.to_proper_string = self.get_proper_whole() + " " + proper_numerator + "/" + self.get_denominator();
				}
			} else {
				self.to_proper_string = self.get_numerator() + "/" + self.get_denominator();
			}
		}
		return self.to_proper_string;
	}

	/// Gets the fraction as a {@link String}.
	/// <p>
	/// The format used is '<em>numerator</em>/<em>denominator</em>' always.
	/// </p>
	/// @return a {@link String} form of the fraction
	pub fn to_string(&mut self) -> java::lang::String {
		if self.to_string == null {
			self.to_string = self.get_numerator() + "/" + self.get_denominator();
		}
		return self.to_string;
	}
}

impl java::lang::Comparable for Fraction {}

impl java::io::Serializable for Fraction {}

pub static ZERO: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(0, 1);

pub static ONE: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(1, 1);

pub static ONE_HALF: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(1, 2);

pub static ONE_THIRD: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(1, 3);

pub static TWO_THIRDS: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(2, 3);

pub static ONE_QUARTER: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(1, 4);

pub static TWO_QUARTERS: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(2, 4);

pub static THREE_QUARTERS: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(3, 4);

pub static ONE_FIFTH: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(1, 5);

pub static TWO_FIFTHS: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(2, 5);

pub static THREE_FIFTHS: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(3, 5);

pub static FOUR_FIFTHS: crate::org::apache::commons::lang3::math::fraction::Fraction = Fraction::new(4, 5);