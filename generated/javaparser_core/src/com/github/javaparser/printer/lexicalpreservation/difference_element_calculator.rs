use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::printer::concretesyntaxmodel;
use crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel;
use crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CsmChild;
use java::util;

struct DifferenceElementCalculator {
	cache: java::util::Map,
}

impl DifferenceElementCalculator {
	fn matching(a: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, b: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> bool {
		if java::lang::instance_of::<CsmChild>(a) {
			if java::lang::instance_of::<CsmChild>(b) {
				let child_a: CsmChild = a as CsmChild;
				let child_b: CsmChild = b as CsmChild;
				return child_a.get_child().equals(&child_b.get_child());
			}
			if java::lang::instance_of::<CsmToken>(b) {
				return false;
			}
			if java::lang::instance_of::<CsmIndent>(b) {
				return false;
			}
			if java::lang::instance_of::<CsmUnindent>(b) {
				return false;
			}
			return Err(UnsupportedOperationException::new(a.getClass().getSimpleName() + " " + b.getClass().getSimpleName()));
		}
		if java::lang::instance_of::<CsmToken>(a) {
			if java::lang::instance_of::<CsmToken>(b) {
				// fix #2382:
				// Tokens are described by their type AND their content
				// and TokenContentCalculator. By using .equals(), all
				// three values are compared.
				let child_a: CsmToken = a as CsmToken;
				let child_b: CsmToken = b as CsmToken;
				return child_a.equals(child_b);
			}
			if java::lang::instance_of::<CsmChild>(b) {
				return false;
			}
			if java::lang::instance_of::<CsmIndent>(b) {
				return false;
			}
			if java::lang::instance_of::<CsmUnindent>(b) {
				return false;
			}
			return Err(UnsupportedOperationException::new(a.getClass().getSimpleName() + " " + b.getClass().getSimpleName()));
		}
		if java::lang::instance_of::<CsmIndent>(a) {
			return java::lang::instance_of::<CsmIndent>(b);
		}
		if java::lang::instance_of::<CsmUnindent>(a) {
			return java::lang::instance_of::<CsmUnindent>(b);
		}
		return Err(UnsupportedOperationException::new(a.getClass().getSimpleName() + " " + b.getClass().getSimpleName()));
	}

	/// Remove from the difference all the elements related to indentation.
	/// This is mainly intended for test purposes.
	fn remove_indentation_elements(elements: &java::util::List) {
		elements.removeIf(|el| java::lang::instance_of::<CsmIndent>(el.get_element()) || java::lang::instance_of::<CsmUnindent>(el.get_element()));
	}

	pub fn new() -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element_calculator::DifferenceElementCalculator {
		let mut self_ = DifferenceElementCalculator {
			cache: null,
		};

		self_.cache = HashMap::new();
		self_
	}

	fn replacement(&self, a: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, b: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement) -> bool {
		if java::lang::instance_of::<CsmIndent>(a) || java::lang::instance_of::<CsmIndent>(b) || java::lang::instance_of::<CsmUnindent>(a) || java::lang::instance_of::<CsmUnindent>(b) {
			return false;
		}
		if java::lang::instance_of::<CsmChild>(a) {
			if java::lang::instance_of::<CsmChild>(b) {
				let child_a: CsmChild = a as CsmChild;
				let child_b: CsmChild = b as CsmChild;
				return child_a.get_child().getClass().equals(&child_b.get_child().getClass());
			}
			if java::lang::instance_of::<CsmToken>(b) {
				return false;
			}
			return Err(UnsupportedOperationException::new(a.getClass().getSimpleName() + " " + b.getClass().getSimpleName()));
		}
		if java::lang::instance_of::<CsmToken>(a) {
			if java::lang::instance_of::<CsmToken>(b) {
				let child_a: CsmToken = a as CsmToken;
				let child_b: CsmToken = b as CsmToken;
				return child_a.get_token_type() == child_b.get_token_type();
			}
			if java::lang::instance_of::<CsmChild>(b) {
				return false;
			}
		}
		return Err(UnsupportedOperationException::new(a.getClass().getSimpleName() + " " + b.getClass().getSimpleName()));
	}

	/// Find the positions of all the given children.
	fn find_children_positions(&self, calculated_syntax_model: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel) -> java::util::List {
		let positions: List = ArrayList::new();
		for i in 0..calculated_syntax_model.elements.size() {
			let element: CsmElement = calculated_syntax_model.elements.get(i);
			if java::lang::instance_of::<CsmChild>(element) {
				positions.add(ChildPositionInfo::new(&(element as CsmChild).get_child(), i));
			}
		}
		return positions;
	}

	/// Calculate the Difference between two CalculatedSyntaxModel elements, determining which elements were kept,
	/// which were added and which were removed.
	fn calculate(&self, original: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel, after: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel) -> java::util::List {
		// For performance reasons we use the positions of matching children
		// to guide the calculation of the difference
		//
		// Suppose we have:
		// qwerty[A]uiop
		// qwer[A]uiop
		//
		// with [A] being a child and lowercase letters being tokens
		//
		// We would calculate the Difference between "qwerty" and "qwer" then we know the A is kept, and then we
		// would calculate the difference between "uiop" and "uiop"
		let children_in_original: List = self.find_children_positions(original);
		let children_in_after: List = self.find_children_positions(after);
		let common_children: List = ArrayList::new(children_in_original);
		common_children.retainAll(children_in_after);
		let elements: List = LinkedList::new();
		let mut original_index: i32 = 0;
		let mut after_index: i32 = 0;
		let mut common_children_index: i32 = 0;
		// undefined
		let mut pos_of_next_child_in_original: i32 = -1;
		// undefined
		let mut pos_of_next_child_in_after: i32 = -1;
		// following this child and the common element in the list.
		while common_children_index < common_children.size() {
			let child: ChildPositionInfo = common_children.get({ let common_children_index_ = common_children_index; common_children_index += 1; common_children_index_ });
			// search the position of the node "child" in the original list of cms element
			/* final */ let current_pos_of_next_child_in_original: i32 = pos_of_next_child_in_original;
			/* final */ let current_pos_of_next_child_in_after: i32 = pos_of_next_child_in_after;
			pos_of_next_child_in_original = children_in_original.stream().filter(|i| i.equals(child)).map(|i| i.position).filter(|position| position > current_pos_of_next_child_in_original).findFirst().orElse(pos_of_next_child_in_original);
			// search the position of the node "child" in the modified list of cms element
			pos_of_next_child_in_after = children_in_after.stream().filter(|i| i.equals(child)).map(|i| i.position).filter(|position| position > current_pos_of_next_child_in_after).findFirst().orElse(pos_of_next_child_in_after);
			// modification but the previous position in the list was that of element 'a'.
			if original_index < pos_of_next_child_in_original || after_index < pos_of_next_child_in_after {
				// defines the sublist of elements located before the common element
				let original_sub: CalculatedSyntaxModel = if original_index < pos_of_next_child_in_original { original.sub(original_index, pos_of_next_child_in_original) } else { CalculatedSyntaxModel::new(Collections::EMPTY_LIST) };
				let after_sub: CalculatedSyntaxModel = if after_index < pos_of_next_child_in_after { after.sub(after_index, pos_of_next_child_in_after) } else { CalculatedSyntaxModel::new(Collections::EMPTY_LIST) };
				elements.addAll(&self.calculate_impl(original_sub, after_sub));
			}
			if after_index <= pos_of_next_child_in_after {
				// we need to keep the current common node
				elements.add(Kept::new(CsmChild::new(child.node)));
			} else {
				// In this case the current node was not found in the list after change
				// so we need to remove it.
				elements.add(Removed::new(CsmChild::new(child.node)));
			}
			original_index = if original_index <= pos_of_next_child_in_original { pos_of_next_child_in_original + 1 } else { original_index };
			after_index = if after_index <= pos_of_next_child_in_after { pos_of_next_child_in_after + 1 } else { after_index };
		}
		if original_index < original.elements.size() || after_index < after.elements.size() {
			let original_sub: CalculatedSyntaxModel = if original_index < original.elements.size() { original.sub(original_index, &original.elements.size()) } else { CalculatedSyntaxModel::new(Collections::EMPTY_LIST) };
			let after_sub: CalculatedSyntaxModel = if after_index < after.elements.size() { after.sub(after_index, &after.elements.size()) } else { CalculatedSyntaxModel::new(Collections::EMPTY_LIST) };
			elements.addAll(&self.calculate_impl(original_sub, after_sub));
		}
		return elements;
	}

	fn consider_removal(&self, node_text_for_child: &crate::com::github::javaparser::printer::lexicalpreservation::node_text::NodeText, elements: &java::util::List) /* thrown(java.lang.UnsupportedOperationException) */ {
		for el in node_text_for_child.get_elements() {
			if java::lang::instance_of::<ChildTextElement>(el) {
				let cte: ChildTextElement = el as ChildTextElement;
				self.consider_removal(&LexicalPreservingPrinter::get_or_create_node_text(&cte.get_child()), elements)?;
			} else if java::lang::instance_of::<TokenTextElement>(el) {
				let tte: TokenTextElement = el as TokenTextElement;
				elements.add(Removed::new(CsmToken::new(&tte.get_token_kind(), &tte.get_text())));
			} else {
				return Err(UnsupportedOperationException::new(&el.toString()));
			}
		}
	}

	fn consider_removal(&self, removed_element: &crate::com::github::javaparser::printer::concretesyntaxmodel::csm_element::CsmElement, mut original_index: i32, elements: &java::util::List) -> i32 {
		let mut dealt_with: bool = false;
		if java::lang::instance_of::<CsmChild>(removed_element) {
			let removed_child: CsmChild = removed_element as CsmChild;
			if java::lang::instance_of::<Type>(removed_child.get_child()) && removed_child.get_child().get_parent_node().isPresent() && java::lang::instance_of::<VariableDeclarator>(removed_child.get_child().get_parent_node().get()) {
				let node_text_for_child: NodeText = LexicalPreservingPrinter::get_or_create_node_text(&removed_child.get_child());
				self.consider_removal(node_text_for_child, elements)?;
				original_index += 1;
				dealt_with = true;
			}
		}
		if !dealt_with {
			elements.add(Removed::new(removed_element));
			original_index += 1;
		}
		return original_index;
	}

	fn calculate_impl(&self, original: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel, after: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel) -> java::util::List {
		let key: String = original.hash_code() + "-" + after.hash_code();
		if self.cache.containsKey(key) {
			return self.cache.get(key);
		}
		let result: List = self.calculate_impl2(original, after);
		self.cache.put(key, result);
		return result;
	}

	fn calculate_impl2(&self, original: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel, after: &crate::com::github::javaparser::printer::lexicalpreservation::lexical_difference_calculator::CalculatedSyntaxModel) -> java::util::List {
		// This list will hold the final differences between the two models.
		let elements: List = LinkedList::new();
		// Pointers to traverse both sequences (before and after).
		let mut original_index: i32 = 0;
		let mut after_index: i32 = 0;
		// and moving just one side forward when we have an element kept or removed
		loop {
			// elements remain only in the original sequence everything left must be marked as removed.
			if original_index < original.elements.size() && after_index >= after.elements.size() {
				let removed_element: CsmElement = original.elements.get(original_index);
				original_index = self.consider_removal(removed_element, original_index, elements)?;
			// elements remain only in the "after" sequence everything left must be marked as added.
			} else if original_index >= original.elements.size() && after_index < after.elements.size() {
				elements.add(Added::new(&after.elements.get(after_index)));
				after_index += 1;
			} else {
				let next_original: CsmElement = original.elements.get(original_index);
				let next_after: CsmElement = after.elements.get(after_index);
				if (java::lang::instance_of::<CsmMix>(next_original)) && (java::lang::instance_of::<CsmMix>(next_after)) {
					// If sub-elements are identical, mark everything as kept
					if (next_after as CsmMix).get_elements().equals(&(next_original as CsmMix).get_elements()) {
						// No reason to deal with a reshuffled, we are just going to keep everything as it is
						(next_after as CsmMix).get_elements().forEach(|el| elements.add(Kept::new(el)));
					} else {
						// Otherwise, same type but with shuffled/reorganized content
						elements.add(Reshuffled::new(next_original as CsmMix, next_after as CsmMix));
					}
					original_index += 1;
					after_index += 1;
				} else if crate::com::github::javaparser::printer::lexicalpreservation::difference_element_calculator::DifferenceElementCalculator::matching(next_original, next_after)? {
					// The two elements match according to a custom "matching" rule
					elements.add(Kept::new(next_original));
					original_index += 1;
					after_index += 1;
				} else if self.replacement(next_original, next_after)? {
					// The two elements represent a replacement: remove the old one and add the new one.
					original_index = self.consider_removal(next_original, original_index, elements)?;
					elements.add(Added::new(next_after));
					after_index += 1;
				// Ambiguous case: it could be either an addition or a removal.
				} else {
					// We can try to remove the element or add it and look which one leads to the lower difference
					// Try hypothesis A: treat "nextAfter" as an addition
					let adding_elements: List = self.calculate(&original.from(original_index), &after.from(after_index + 1));
					let cost_adding_elements: i64 = self.cost(adding_elements);
					// Try hypothesis B: treat "nextOriginal" as a removal
					let mut removing_elements: List = null;
					if cost_adding_elements > 0 {
						removing_elements = self.calculate(&original.from(original_index + 1), &after.from(after_index));
					}
					// Choose the cheaper option based on cost.
					if removing_elements == null || self.cost(removing_elements) > self.cost(adding_elements) {
						elements.add(Added::new(next_after));
						after_index += 1;
					} else {
						elements.add(Removed::new(next_original));
						original_index += 1;
					}
				}
			}
			if !(original_index < original.elements.size() || after_index < after.elements.size()) {
				break;
			}
		}
		return elements;
	}

	fn cost(&self, elements: &java::util::List) -> i64 {
		return elements.stream().filter(|e| !(java::lang::instance_of::<Kept>(e))).count();
	}
}

// internally keep track of a node position in a List<CsmElement>
pub struct ChildPositionInfo {
	node: crate::com::github::javaparser::ast::node::Node,
	position: java::lang::Integer,
}

impl ChildPositionInfo {
	fn new(node: &crate::com::github::javaparser::ast::node::Node, position: &java::lang::Integer) -> crate::com::github::javaparser::printer::lexicalpreservation::difference_element_calculator::ChildPositionInfo {
		let mut self_ = ChildPositionInfo {
			node: null,
			position: null,
		};

		self_.node = node;
		self_.position = position;
		self_
	}

	pub fn equals(&self, other: &java::lang::Object) -> bool {
		if other == null || !(java::lang::instance_of::<ChildPositionInfo>(other)) {
			return false;
		}
		let cpi: ChildPositionInfo = other as ChildPositionInfo;
		// If the nodes have no declared position they are considered equal.
		return self.node.equals(cpi.node) && (self.node.has_range() == false && cpi.node.has_range() == false || (self.node.has_range() && cpi.node.has_range() && self.node.get_range().get().contains(&cpi.node.get_range().get())));
	}

	pub fn hash_code(&self) -> i32 {
		return self.node.hash_code() + self.position.hashCode();
	}
}