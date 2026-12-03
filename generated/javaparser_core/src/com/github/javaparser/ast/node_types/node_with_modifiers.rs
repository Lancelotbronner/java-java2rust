use crate::com::github::javaparser::ast::node_list::NodeList::toNodeList;
use crate::com::github::javaparser::ast::access_specifier::AccessSpecifier;
use crate::com::github::javaparser::ast::modifier::Modifier;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use java::util::Arrays;
use java::util::List;

/// A Node with Modifiers.
/// Note that not all modifiers may be valid for this node.
pub trait NodeWithModifiers<N: crate::com::github::javaparser::ast::node::Node> {
	/// Return the modifiers of this variable declaration.
	/// Warning: modifying the returned set will not trigger observers,
	/// you have to use setModifiers for that.
	/// @return modifiers
	/// @see Modifier
	fn get_modifiers(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn set_modifiers(&self, modifiers: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn add_modifier(&self, new_modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> N {
		let existing_modifiers: NodeList<Modifier> = NodeList::new(&self.get_modifiers());
		for new_modifier in new_modifiers {
			let already_present: bool = existing_modifiers.stream().anyMatch(|m| m.get_keyword() == new_modifier);
			if !already_present {
				existing_modifiers.add(Modifier::new(new_modifier));
			}
		}
		self.set_modifiers(existing_modifiers);
		return self as N;
	}

	fn remove_modifier(&self, modifiers_to_remove: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> N {
		let modifiers_to_remove_as_list: List = Arrays::asList(modifiers_to_remove);
		let remaining: NodeList<Modifier> = self.get_modifiers().stream().filter(|existing_modifier| !modifiers_to_remove_as_list.contains(&existing_modifier.get_keyword())).collect(&crate::com::github::javaparser::ast::node_list::NodeList::to_node_list());
		self.set_modifiers(remaining);
		return self as N;
	}

	fn set_modifier(&self, m: &crate::com::github::javaparser::ast::modifier::Keyword, set: bool) -> N {
		if set {
			return self.add_modifier(m);
		}
		return self.remove_modifier(m);
	}

	/// @param modifier the modifer being searched for
	/// @return true if the modifier has been explicitly added to this node, else false
	fn has_modifier(&self, modifier: &crate::com::github::javaparser::ast::modifier::Keyword) -> bool {
		for m in self.get_modifiers() {
			if m.get_keyword() == modifier {
				return true;
			}
		}
		return false;
	}

	/// Creates a list of modifier nodes corresponding to the keywords passed, and set it.
	fn set_modifiers(&self, modifiers: &[crate::com::github::javaparser::ast::modifier::Keyword]) -> N {
		return self.set_modifiers(&Arrays::stream(modifiers).map(Modifier::new).collect(&crate::com::github::javaparser::ast::node_list::NodeList::to_node_list()));
	}

	/// @return the access specifier as far as it can be derived from the modifiers.
	/// Does not take anything else into account (like "interface methods are implicitly public")
	fn get_access_specifier(&self) -> crate::com::github::javaparser::ast::access_specifier::AccessSpecifier {
		for modifier in self.get_modifiers() {
			match modifier.get_keyword() {
				Keyword::Public => crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Public,
				Keyword::Protected => crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Protected,
				Keyword::Private => crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::Private,
			}
		}
		return crate::com::github::javaparser::ast::access_specifier::AccessSpecifier::None;
	}
}