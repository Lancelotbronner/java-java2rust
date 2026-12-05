use crate::com::github::javaparser::utils::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use crate::com::github::javaparser::ast::visitor::visitable::Visitable;
use crate::com::github::javaparser::ast::visitor::void_visitor::VoidVisitor;
use java::util::Collection;
use java::util::HashMap;
use java::util::Map;
use java::util::Set;
use java::util::stream::Collectors;

/// A map that overrides the equals and hashcode calculation of the added nodes
/// by using another equals and hashcode visitor for those methods.
pub struct VisitorMap<N, V> {
	inner_map: Map = HashMap::new(),
	hashcode_visitor: GenericVisitor,
	equals_visitor: GenericVisitor,
}

impl<N, V> VisitorMap {
	pub fn new(hashcode_visitor: &GenericVisitor, equals_visitor: &GenericVisitor) -> VisitorMap {
		let mut self_ = VisitorMap {
			hashcode_visitor: null,
			equals_visitor: null,
			..
		};

		self_.hashcodeVisitor = hashcode_visitor;
		self_.equalsVisitor = equals_visitor;
		self_
	}

	pub fn size(&self) -> i32 {
		return self.inner_map.size();
	}

	pub fn is_empty(&self) -> bool {
		return self.inner_map.isEmpty();
	}

	pub fn contains_key(&self, key: &Object) -> bool {
		return self.inner_map.containsKey(EqualsHashcodeOverridingFacade::new(key as N));
	}

	pub fn contains_value(&self, value: &Object) -> bool {
		return self.inner_map.containsValue(value);
	}

	pub fn get(&self, key: &Object) -> V {
		return self.inner_map.get(EqualsHashcodeOverridingFacade::new(key as N));
	}

	pub fn put(&self, key: N, value: V) -> V {
		return self.inner_map.put(EqualsHashcodeOverridingFacade::new(key), value);
	}

	pub fn remove(&self, key: &Object) -> V {
		return self.inner_map.remove(EqualsHashcodeOverridingFacade::new(key as N));
	}

	pub fn put_all(&self, m: &Map) {
		m.forEach(self::put);
	}

	pub fn clear(&self) {
		self.inner_map.clear();
	}

	pub fn key_set(&self) -> Set {
		return self.inner_map.keySet().stream().map(|k| k.overridden).collect(&Collectors::toSet());
	}

	pub fn values(&self) -> Collection {
		return self.inner_map.values();
	}

	pub fn entry_set(&self) -> Set {
		return self.inner_map.entrySet().stream().map(|e| HashMap.SimpleEntry<>::new(e.getKey().overridden, &e.getValue())).collect(&Collectors::toSet());
	}
}

impl<N, V> Map for VisitorMap<N, V> {}

struct EqualsHashcodeOverridingFacade {
	overridden: N,
}

impl EqualsHashcodeOverridingFacade {
	fn new(overridden: N) -> EqualsHashcodeOverridingFacade {
		let mut self_ = EqualsHashcodeOverridingFacade {
			overridden: null,
		};

		self_.overridden = overridden;
		self_
	}

	pub fn accept<R, A>(&self, v: &GenericVisitor, arg: A) -> R {
		return Err(AssertionError::new());
	}

	pub fn accept<A>(&self, v: &VoidVisitor, arg: A) /* thrown(java.lang.AssertionError) */ {
		return Err(AssertionError::new());
	}

	pub fn hash_code(&self) -> i32 {
		return self.overridden.accept(hashcode_visitor, null);
	}

	pub fn equals(&self, obj: &Object) -> bool {
		if obj == null || !(java::lang::instance_of::<EqualsHashcodeOverridingFacade>(obj)) {
			return false;
		}
		return self.overridden.accept(equals_visitor, (obj as EqualsHashcodeOverridingFacade).overridden);
	}
}

impl Visitable for EqualsHashcodeOverridingFacade {}