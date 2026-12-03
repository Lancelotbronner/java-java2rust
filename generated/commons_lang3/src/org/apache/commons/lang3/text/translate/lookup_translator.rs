use java::io::IOException;
use java::io::Writer;
use java::util::HashMap;
use java::util::HashSet;

/// Translates a value using a lookup table.
/// @since 3.0
/// @deprecated As of <a href="https://commons.apache.org/proper/commons-lang/changes-report.html#a3.6">3.6</a>, use Apache Commons Text
/// <a href="https://commons.apache.org/proper/commons-text/javadocs/api-release/org/apache/commons/text/translate/LookupTranslator.html">
/// LookupTranslator</a>.
pub trait LookupTranslator: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {}

pub struct LookupTranslator {
	base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator,
	lookup_map: java::util::HashMap,
	prefix_set: java::util::HashSet,
	shortest: i32,
	longest: i32,
}

impl crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator for LookupTranslator {
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// check if translation exists for the input at position index
		if self.prefix_set.contains(&input.charAt(index)) {
			let mut max: i32 = self.longest;
			if index + self.longest > input.length() {
				max = input.length() - index;
			}
			// implement greedy algorithm by trying maximum match first
			{
				let mut i: i32 = max;
				while i >= self.shortest {
					/* final */ let sub_seq: CharSequence = input.subSequence(index, index + i);
					/* final */ let result: String = self.lookup_map.get(&sub_seq.toString());
					if result != null {
						out.write(result);
						return i;
					}
					i -= 1;
				}
			}
		}
		return 0;
	}
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// check if translation exists for the input at position index
		if self.prefix_set.contains(&input.charAt(index)) {
			let mut max: i32 = self.longest;
			if index + self.longest > input.length() {
				max = input.length() - index;
			}
			// implement greedy algorithm by trying maximum match first
			{
				let mut i: i32 = max;
				while i >= self.shortest {
					/* final */ let sub_seq: CharSequence = input.subSequence(index, index + i);
					/* final */ let result: String = self.lookup_map.get(&sub_seq.toString());
					if result != null {
						out.write(result);
						return i;
					}
					i -= 1;
				}
			}
		}
		return 0;
	}
	/// {@inheritDoc}
	fn translate(&self, input: &java::lang::CharSequence, index: i32, out: &java::io::Writer) -> i32 {
		// check if translation exists for the input at position index
		if self.prefix_set.contains(&input.charAt(index)) {
			let mut max: i32 = self.longest;
			if index + self.longest > input.length() {
				max = input.length() - index;
			}
			// implement greedy algorithm by trying maximum match first
			{
				let mut i: i32 = max;
				while i >= self.shortest {
					/* final */ let sub_seq: CharSequence = input.subSequence(index, index + i);
					/* final */ let result: String = self.lookup_map.get(&sub_seq.toString());
					if result != null {
						out.write(result);
						return i;
					}
					i -= 1;
				}
			}
		}
		return 0;
	}
	/// Helper method to create a merger of this translator with another set of
	/// translators. Useful in customizing the standard functionality.
	/// @param translators CharSequenceTranslator array of translators to merge with this one.
	/// @return CharSequenceTranslator merging this translator with the others.
	fn with(&self, translators: &[crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator]) -> crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator {
		/* final */ let new_array: [Option<CharSequenceTranslator>; translators.length + 1] = [None; translators.length + 1];
		new_array[0] = self;
		return AggregateTranslator::new(&ArrayUtils::arraycopy(translators, 0, new_array, 1, translators.length));
	}
}

impl crate::org::apache::commons::lang3::text::translate::lookup_translator::LookupTranslator for LookupTranslator {

}

impl LookupTranslator {
	pub fn new(lookup: &[&[java::lang::CharSequence]]) -> crate::org::apache::commons::lang3::text::translate::lookup_translator::LookupTranslator {
		let mut self_ = LookupTranslator {
			base: crate::org::apache::commons::lang3::text::translate::char_sequence_translator::CharSequenceTranslator::new(),
			lookup_map: null,
			prefix_set: null,
			shortest: 0,
			longest: 0,
		};

		self_.lookup_map = HashMap::new();
		self_.prefix_set = HashSet::new();
		let mut tmp_shortest: i32 = Integer::MAX_VALUE;
		let mut tmp_longest: i32 = 0;
		if lookup != null {
			for /* final */ seq in lookup {
				self_.lookupMap.put(&seq[0].toString(), &seq[1].toString());
				self_.prefixSet.add(&seq[0].charAt(0));
				/* final */ let sz: i32 = seq[0].length();
				if sz < tmp_shortest {
					tmp_shortest = sz;
				}
				if sz > tmp_longest {
					tmp_longest = sz;
				}
			}
		}
		self_.shortest = tmp_shortest;
		self_.longest = tmp_longest;
		self_
	}
}