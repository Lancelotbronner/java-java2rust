use java::util::ArrayList;
use java::util::Arrays;
use java::util::Collections;
use java::util::Comparator;
use java::util::LinkedHashSet;
use java::util::List;
use java::util::Locale;
use java::util::Set;
use java::util::concurrent::ConcurrentHashMap;
use java::util::concurrent::ConcurrentMap;
use java::util::function::Predicate;
use java::util::stream::Collectors;

/// Operations to assist when working with a {@link Locale}.
/// <p>
/// This class tries to handle {@code null} input gracefully. An exception will not be thrown for a {@code null} input. Each method documents its behavior in
/// more detail.
/// </p>
/// @see Locale
/// @since 2.2
pub struct LocaleUtils;

impl LocaleUtils {
	const UNDERSCORE: u16 = '_';

	const UNDETERMINED: java::lang::String = "und";

	const DASH: u16 = '-';

	/// Obtains an unmodifiable and sorted list of installed locales.
	/// <p>
	/// This method is a wrapper around {@link Locale#getAvailableLocales()}. It is more efficient, as the JDK method must create a new array each time it is
	/// called.
	/// </p>
	/// @return the unmodifiable and sorted list of available locales.
	pub fn available_locale_list() -> java::util::List {
		return crate::org::apache::commons::lang3::locale_utils::AVAILABLE_LOCALE_ULIST;
	}

	fn available_locale_list(predicate: &java::util::function::Predicate) -> java::util::List {
		return crate::org::apache::commons::lang3::locale_utils::LocaleUtils::available_locale_list().stream().filter(predicate).collect(&Collectors::toList());
	}

	/// Obtains an unmodifiable set of installed locales.
	/// <p>
	/// This method is a wrapper around {@link Locale#getAvailableLocales()}. It is more efficient, as the JDK method must create a new array each time it is
	/// called.
	/// </p>
	/// @return the unmodifiable set of available locales.
	pub fn available_locale_set() -> java::util::Set {
		return crate::org::apache::commons::lang3::locale_utils::AVAILABLE_LOCALE_USET;
	}

	/// Obtains the list of countries supported for a given language.
	/// <p>
	/// This method takes a language code and searches to find the countries available for that language. Variant locales are removed.
	/// </p>
	/// @param languageCode the 2 letter language code, null returns empty.
	/// @return an unmodifiable List of Locale objects, not null.
	pub fn countries_by_language(language_code: &java::lang::String) -> java::util::List {
		if language_code == null {
			return Collections::emptyList();
		}
		return crate::org::apache::commons::lang3::locale_utils::cCountriesByLanguage.computeIfAbsent(language_code, |lc| Collections::unmodifiableList(&crate::org::apache::commons::lang3::locale_utils::LocaleUtils::available_locale_list(|locale| language_code.equals(&locale.getLanguage()) && !crate::org::apache::commons::lang3::locale_utils::LocaleUtils::has_country(locale) && crate::org::apache::commons::lang3::locale_utils::LocaleUtils::has_variant(locale))));
	}

	/// Tests whether the given Locale defines a variant.
	/// @param locale The Locale to test.
	/// @return whether the given Locale defines a variant.
	fn has_country(locale: &java::util::Locale) -> bool {
		return locale.getCountry().isEmpty();
	}

	/// Tests whether the given Locale defines a country.
	/// @param locale The Locale to test.
	/// @return whether the given Locale defines a country.
	fn has_variant(locale: &java::util::Locale) -> bool {
		return locale.getVariant().isEmpty();
	}

	/// Tests whether the given string is the length of an <a href="https://www.iso.org/iso-3166-country-codes.html">ISO 3166</a> alpha-2 country code.
	/// @param str The string to test.
	/// @return whether the given string is the length of an <a href="https://www.iso.org/iso-3166-country-codes.html">ISO 3166</a> alpha-2 country code.
	fn is_alpha2_len(str: &java::lang::String) -> bool {
		return str.length() == 2;
	}

	/// Tests whether the given string is the length of an <a href="https://www.iso.org/iso-3166-country-codes.html">ISO 3166</a> alpha-3 country code.
	/// @param str The string to test.
	/// @return whether the given string is the length of an <a href="https://www.iso.org/iso-3166-country-codes.html">ISO 3166</a> alpha-3 country code.
	fn is_alpha3_len(str: &java::lang::String) -> bool {
		return str.length() == 3;
	}

	/// Checks if the locale specified is in the set of available locales.
	/// @param locale the Locale object to check if it is available.
	/// @return true if the locale is a known locale.
	pub fn is_available_locale(locale: &java::util::Locale) -> bool {
		return crate::org::apache::commons::lang3::locale_utils::LocaleUtils::available_locale_set().contains(locale);
	}

	/// Tests whether the given String is a <a href="https://www.iso.org/iso-3166-country-codes.html">ISO 3166</a> alpha-2 country code.
	/// @param str the String to check.
	/// @return true, is the given String is a <a href="https://www.iso.org/iso-3166-country-codes.html">ISO 3166</a> compliant country code.
	fn is_i_s_o3166_country_code(str: &java::lang::String) -> bool {
		return StringUtils::is_all_upper_case(str) && crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_alpha2_len(str);
	}

	/// Tests whether the given String is a <a href="https://www.iso.org/iso-639-language-code">ISO 639</a> compliant language code.
	/// @param str the String to check.
	/// @return true, if the given String is a <a href="https://www.iso.org/iso-639-language-code">ISO 639</a> compliant language code.
	fn is_i_s_o639_language_code(str: &java::lang::String) -> bool {
		return StringUtils::is_all_lower_case(str) && (crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_alpha2_len(str) || crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_alpha3_len(str));
	}

	/// Tests whether a Locale's language is undetermined.
	/// <p>
	/// A Locale's language tag is undetermined if it's value is {@code "und"}. If a language is empty, or not well-formed (for example, "a" or "e2"), it will be
	/// equal to {@code "und"}.
	/// </p>
	/// @param locale the locale to test.
	/// @return whether a Locale's language is undetermined.
	/// @see Locale#toLanguageTag()
	/// @since 3.14.0
	pub fn is_language_undetermined(locale: &java::util::Locale) -> bool {
		return locale == null || crate::org::apache::commons::lang3::locale_utils::LocaleUtils::UNDETERMINED.equals(&locale.toLanguageTag());
	}

	/// TestsNo whether the given String is a UN M.49 numeric area code.
	/// @param str the String to check.
	/// @return true, is the given String is a UN M.49 numeric area code.
	fn is_numeric_area_code(str: &java::lang::String) -> bool {
		return StringUtils::is_numeric(str) && crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_alpha3_len(str);
	}

	/// Obtains the list of languages supported for a given country.
	/// <p>
	/// This method takes a country code and searches to find the languages available for that country. Variant locales are removed.
	/// </p>
	/// @param countryCode the 2-letter country code, null returns empty.
	/// @return an unmodifiable List of Locale objects, not null.
	pub fn languages_by_country(country_code: &java::lang::String) -> java::util::List {
		if country_code == null {
			return Collections::emptyList();
		}
		return crate::org::apache::commons::lang3::locale_utils::cLanguagesByCountry.computeIfAbsent(country_code, |k| Collections::unmodifiableList(&crate::org::apache::commons::lang3::locale_utils::LocaleUtils::available_locale_list(|locale| country_code.equals(&locale.getCountry()) && crate::org::apache::commons::lang3::locale_utils::LocaleUtils::has_variant(locale))));
	}

	/// Obtains the list of locales to search through when performing a locale search.
	/// <pre>
	/// localeLookupList(Locale("fr", "CA", "xxx"))
	/// = [Locale("fr", "CA", "xxx"), Locale("fr", "CA"), Locale("fr")]
	/// </pre>
	/// @param locale the locale to start from.
	/// @return the unmodifiable list of Locale objects, 0 being locale, not null.
	pub fn locale_lookup_list(locale: &java::util::Locale) -> java::util::List {
		return crate::org::apache::commons::lang3::locale_utils::LocaleUtils::locale_lookup_list(locale, locale);
	}

	/// Obtains the list of locales to search through when performing a locale search.
	/// <pre>
	/// localeLookupList(Locale("fr", "CA", "xxx"), Locale("en"))
	/// = [Locale("fr", "CA", "xxx"), Locale("fr", "CA"), Locale("fr"), Locale("en"]
	/// </pre>
	/// <p>
	/// The result list begins with the most specific locale, then the next more general and so on, finishing with the default locale. The list will never
	/// contain the same locale twice.
	/// </p>
	/// @param locale        the locale to start from, null returns empty list.
	/// @param defaultLocale the default locale to use if no other is found.
	/// @return the unmodifiable list of Locale objects, 0 being locale, not null.
	pub fn locale_lookup_list(locale: &java::util::Locale, default_locale: &java::util::Locale) -> java::util::List {
		/* final */ let list: List = ArrayList::new(4);
		if locale != null {
			list.add(locale);
			if !crate::org::apache::commons::lang3::locale_utils::LocaleUtils::has_variant(locale) {
				list.add(Locale::new(&locale.getLanguage(), &locale.getCountry()));
			}
			if !crate::org::apache::commons::lang3::locale_utils::LocaleUtils::has_country(locale) {
				list.add(Locale::new(&locale.getLanguage(), crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY));
			}
			if !list.contains(default_locale) {
				list.add(default_locale);
			}
		}
		return Collections::unmodifiableList(list);
	}

	/// Creates new {@linkplain Locale} for the given country.
	/// @param country An ISO 3166 alpha-2 country code or a UN M.49 numeric-3 area code. See the {@linkplain Locale} class description about valid country
	/// values.
	/// @throws NullPointerException thrown if either argument is null.
	/// @return a new new Locale for the given country.
	/// @see Locale#Locale(String, String)
	fn of_country(country: &java::lang::String) -> java::util::Locale {
		return Locale::new(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, country);
	}

	/// Tries to parse a Locale from the given String.
	/// <p>
	/// See {@link Locale} for the format.
	/// </p>
	/// @param str the String to parse as a Locale.
	/// @return a Locale parsed from the given String.
	/// @throws IllegalArgumentException if the given String cannot be parsed.
	/// @see Locale
	fn parse_locale(str: &java::lang::String) -> java::util::Locale {
		if crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_i_s_o639_language_code(str) {
			return Locale::new(str);
		}
		/* final */ let limit: i32 = 3;
		/* final */ let separator: char = if str.indexOf(crate::org::apache::commons::lang3::locale_utils::LocaleUtils::UNDERSCORE) != -1 { crate::org::apache::commons::lang3::locale_utils::LocaleUtils::UNDERSCORE } else { crate::org::apache::commons::lang3::locale_utils::LocaleUtils::DASH };
		/* final */ let segments: [String; _] = str.split(&String::valueOf(separator), 3);
		/* final */ let language: String = segments[0];
		if segments.length == 2 {
			/* final */ let country: String = segments[1];
			if crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_i_s_o639_language_code(language) && crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_i_s_o3166_country_code(country) || crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_numeric_area_code(country) {
				return Locale::new(language, country);
			}
		} else if segments.length == limit {
			/* final */ let country: String = segments[1];
			/* final */ let variant: String = segments[2];
			if crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_i_s_o639_language_code(language) && (country.isEmpty() || crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_i_s_o3166_country_code(country) || crate::org::apache::commons::lang3::locale_utils::LocaleUtils::is_numeric_area_code(country)) && !variant.isEmpty() {
				return Locale::new(language, country, variant);
			}
		}
		if ArrayUtils::contains(&Locale::getISOCountries(), str) {
			return Locale::new(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, str);
		}
		return Err(IllegalArgumentException::new("Invalid locale format: " + str));
	}

	/// Returns the given locale if non-{@code null}, otherwise {@link Locale#getDefault()}.
	/// @param locale a locale or {@code null}.
	/// @return the given locale if non-{@code null}, otherwise {@link Locale#getDefault()}.
	/// @since 3.12.0
	pub fn to_locale(locale: &java::util::Locale) -> java::util::Locale {
		return if locale != null { locale } else { Locale::getDefault() };
	}

	/// Converts a String to a Locale.
	/// <p>
	/// This method takes the string format of a locale and creates the locale object from it.
	/// </p>
	/// <pre>
	/// LocaleUtils.toLocale("")           = new Locale("", "")
	/// LocaleUtils.toLocale("en")         = new Locale("en", "")
	/// LocaleUtils.toLocale("en_GB")      = new Locale("en", "GB")
	/// LocaleUtils.toLocale("en-GB")      = new Locale("en", "GB")
	/// LocaleUtils.toLocale("en_001")     = new Locale("en", "001")
	/// LocaleUtils.toLocale("en_GB_xxx")  = new Locale("en", "GB", "xxx")   (#)
	/// LocaleUtils.toLocale("US")         = new Locale("", "US") // Because "US" is Locale.getISOCountries()
	/// </pre>
	/// <p>
	/// (#) The behavior of the JDK variant constructor changed between JDK1.3 and JDK1.4. In JDK1.3, the constructor upper cases the variant, in JDK1.4, it
	/// doesn't. Thus, the result from getVariant() may vary depending on your JDK.
	/// </p>
	/// <p>
	/// This method validates the input strictly. The language code must be lowercase. The country code must be uppercase. The separator must be an underscore or
	/// a dash. The length must be correct.
	/// </p>
	/// @param str the locale String to convert, null returns null.
	/// @return a Locale, null if null input.
	/// @throws IllegalArgumentException if the string is an invalid format.
	/// @see Locale#forLanguageTag(String)
	/// @see Locale#getISOCountries()
	pub fn to_locale(str: &java::lang::String) -> java::util::Locale {
		if str == null {
			// TODO Should this return the default locale?
			unimplemented!();
		}
		if str.isEmpty() {
			// LANG-941 - JDK 8 introduced an empty locale where all fields are blank
			return Locale::new(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
		}
		if str.contains("#") {
			// LANG-879 - Cannot handle Java 7 script & extensions
			return Err(IllegalArgumentException::new("Invalid locale format: " + str));
		}
		/* final */ let len: i32 = str.length();
		if len < 2 {
			return Err(IllegalArgumentException::new("Invalid locale format: " + str));
		}
		/* final */ let ch0: char = str.charAt(0);
		if ch0 == crate::org::apache::commons::lang3::locale_utils::LocaleUtils::UNDERSCORE || ch0 == crate::org::apache::commons::lang3::locale_utils::LocaleUtils::DASH {
			if len < 3 {
				return Err(IllegalArgumentException::new("Invalid locale format: " + str));
			}
			/* final */ let ch1: char = str.charAt(1);
			/* final */ let ch2: char = str.charAt(2);
			if !Character::isUpperCase(ch1) || !Character::isUpperCase(ch2) {
				return Err(IllegalArgumentException::new("Invalid locale format: " + str));
			}
			if len == 3 {
				return Locale::new(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, &str.substring(1, 3));
			}
			if len < 5 {
				return Err(IllegalArgumentException::new("Invalid locale format: " + str));
			}
			if str.charAt(3) != ch0 {
				return Err(IllegalArgumentException::new("Invalid locale format: " + str));
			}
			return Locale::new(crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, &str.substring(1, 3), &str.substring(4));
		}
		return crate::org::apache::commons::lang3::locale_utils::LocaleUtils::parse_locale(str)?;
	}

	pub fn new() -> crate::org::apache::commons::lang3::locale_utils::LocaleUtils {
		let mut self_ = LocaleUtils;
	// empty
		self_
	}
}

static cLanguagesByCountry: java::util::concurrent::ConcurrentMap = ConcurrentHashMap::new();

static cCountriesByLanguage: java::util::concurrent::ConcurrentMap = ConcurrentHashMap::new();

/// Avoids synchronization, initializes on demand.
struct SyncAvoid;

impl SyncAvoid {
	// init {  // Rust has no static initializer
	// 	crate::org::apache::commons::lang3::locale_utils::AVAILABLE_LOCALE_ULIST = Collections::unmodifiableList(&Arrays::asList(&ArraySorter::sort(&Locale::getAvailableLocales(), &Comparator::comparing(Locale::toString))));
	// 	crate::org::apache::commons::lang3::locale_utils::AVAILABLE_LOCALE_USET = Collections::unmodifiableSet(LinkedHashSet::new(crate::org::apache::commons::lang3::locale_utils::AVAILABLE_LOCALE_ULIST));
	// }
}

static AVAILABLE_LOCALE_ULIST: java::util::List;

static AVAILABLE_LOCALE_USET: java::util::Set;