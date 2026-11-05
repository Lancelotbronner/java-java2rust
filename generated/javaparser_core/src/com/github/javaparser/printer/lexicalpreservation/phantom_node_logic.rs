use java::util::Collections::synchronizedMap;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::observer::ast_observer::AstObserver;
use crate::com::github::javaparser::ast::observer::ast_observer_adapter::AstObserverAdapter;
use crate::com::github::javaparser::ast::r#type::unknown_type::UnknownType;
use java::util::IdentityHashMap;
use java::util::Map;

/// We want to recognize and ignore "phantom" nodes, like the fake type of variable in FieldDeclaration
/// @deprecated This class is no longer used phantom node are now an attribute of each node
pub struct PhantomNodeLogic;

impl PhantomNodeLogic {
	const LEVELS_TO_EXPLORE: i32 = 3;

	fn is_phantom_node(node: &crate::com::github::javaparser::ast::node::Node) -> bool {
		if crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::isPhantomNodeCache.containsKey(node) {
			return crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::isPhantomNodeCache.get(node);
		}
		if java::lang::instance_of::<UnknownType>(node) {
			return true;
		}
		let res: bool = (node.get_parent_node().isPresent() && node.get_parent_node().get().has_range() && node.has_range() && !node.get_parent_node().get().get_range().get().contains(&node.get_range().get()) || crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::PhantomNodeLogic::in_phantom_node(node, crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::PhantomNodeLogic::LEVELS_TO_EXPLORE));
		crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::isPhantomNodeCache.put(node, res);
		node.register(crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::cacheCleaner);
		return res;
	}

	/// A node contained in a phantom node is also a phantom node. We limit how many levels up we check just for performance reasons.
	fn in_phantom_node(node: &crate::com::github::javaparser::ast::node::Node, levels: i32) -> bool {
		return node.get_parent_node().isPresent() && (crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::PhantomNodeLogic::is_phantom_node(&node.get_parent_node().get()) || crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::PhantomNodeLogic::in_phantom_node(&node.get_parent_node().get(), levels - 1));
	}

	/// Clean up the cache used by the LexicalPreserving logic. This should only be used once you're done printing all parsed data with
	/// a JavaParser's configuration setLexicalPreservationEnabled=true.
	pub fn clean_up_cache() {
		crate::com::github::javaparser::printer::lexicalpreservation::phantom_node_logic::isPhantomNodeCache.clear();
	}
}

static isPhantomNodeCache: java::util::Map = java::util::Collections::synchronizedMap(IdentityHashMap::new());

static cacheCleaner: crate::com::github::javaparser::ast::observer::ast_observer::AstObserver = Anon::new();