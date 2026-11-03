/// Access specifier. Represents one of the possible levels of
/// access permitted by the language.
/// @author Federico Tomassetti
/// @since July 2014
pub enum AccessSpecifier {
	Public,
	Private,
	Protected,
	None
}

impl AccessSpecifier {
	pub fn code_represenation(self) -> java::lang::String {
		match self {
			AccessSpecifier::Public => "public",
			AccessSpecifier::Private => "private",
			AccessSpecifier::Protected => "protected",
			AccessSpecifier::None => "",
		}
	}

	pub fn as_string(&self) -> java::lang::String {
		return self.codeRepresenation;
	}
}