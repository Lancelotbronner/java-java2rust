import org.junit.jupiter.api.Test;

public class SuperThisTest {

	// D24 (re-pinned after the D7 rollback): the subclass composes its superclass as
	// `base: crate::B` and `super.m()` lowers to a call on that field, so the superclass's
	// own implementation is selected rather than the subclass's override (see the D7 notes in
	// AGENTS.md). Hierarchy traits + impl-for blocks are emitted (D-T9-1/2/3).
	@Test
	public void canConvertSuperThisAccessToRust() {
		Java2Rust.assertConversion(
			"""
				public class B {
					int x = 1;
					int m() { return 1; }
				}
				public class A extends B {
					int y = 2;
					int m2() {
						return super.m() + this.y;
					}
				}
				""", """
				pub trait B {
					fn m(&self) -> i32;
				}
				
				pub struct B {
					x: i32,
				}
				
				impl crate::B for B {
					fn m(&self) -> i32 { 1 }
				}
				
				pub trait A: crate::B {
					fn m2(&self) -> i32;
				}
				
				pub struct A {
					base: crate::B,
					y: i32,
				}
				
				impl crate::B for A {
					fn m(&self) -> i32 { 1 }
				}
				
				impl crate::A for A {
					fn m2(&self) -> i32 { self.base.m() + self.y }
				}""");
	}

	// A super call and a super field read print the same composed base, so the two forms agree; a
	// package-private superclass prints its field type bare (`base: B`) exactly as a path qualifier would.
	@Test
	public void canPrintSuperFieldsAndCallsOnTheSameBase() {
		Java2Rust.assertConversion(
			"""
				class B {
					int x;
					int m() { return 1; }
				}
				class A extends B {
					int y;
					int m2() { return super.m() + super.x + this.y; }
				}
				""", """
				trait B {
					fn m(&self) -> i32;
				}
				
				struct B {
					x: i32,
				}
				
				impl B for B {
					fn m(&self) -> i32 { 1 }
				}
				
				trait A: B {
					fn m2(&self) -> i32;
				}
				
				struct A {
					base: B,
					y: i32,
				}
				
				impl B for A {
					fn m(&self) -> i32 { 1 }
				}
				
				impl A for A {
					fn m2(&self) -> i32 { self.base.m() + self.base.x + self.y }
				}""");
	}

	// D-MUT: a call on `super` is a call on the instance (its composed `base` half), so a superclass
	// method that mutates a field makes the caller take `&mut self` too — and the inherited read of
	// `this.x` walks the same hop.
	@Test
	public void canMakeAMutatingSuperCallTakeMutSelf() {
		Java2Rust.assertConversion(
			"""
				class B {
					int x;
					void bump() { x = x + 1; }
				}
				class A extends B {
					void n() { super.bump(); }
					int q() { super.bump(); return this.x; }
				}
				""", """
				trait B {
					fn bump(&mut self);
				}
				
				struct B {
					x: i32,
				}
				
				impl B for B {
					fn bump(&mut self) { self.x = self.x + 1 }
				}
				
				trait A: B {
					fn n(&mut self);
					fn q(&mut self) -> i32;
				}
				
				struct A {
					base: B,
				}
				
				impl B for A {
					fn bump(&mut self) { self.base.x = self.base.x + 1 }
				}
				
				impl A for A {
					fn n(&mut self) { self.base.bump() }
					fn q(&mut self) -> i32 {
						self.base.bump();
						return self.base.x;
					}
				}""");
	}

	// The optional type name of `<Type>.super.<member>` — an outer instance or an interface hop — is
	// dropped, exactly as the outer instance of `outer.super(…)` is dropped by constructor delegation.
	// (`Inner` composes no `base`: the half follows a declared superclass, which a nested
	// class has none of, so that struct stays field-less.)
	@Test
	public void canDropTheTypeNameOfAQualifiedSuperCall() {
		Java2Rust.assertConversion(
			"""
				class Outer {
					int m() { return 1; }
					class Inner {
						int n() { return Outer.super.m(); }
					}
				}
				""", """
				struct Outer;
				
				impl Outer {
					fn m(&self) -> i32 {
						return 1;
					}
				}
				
				struct Inner;
				
				impl Inner {
					fn n(&self) -> i32 {
						return self.base.m();
					}
				}""");
	}

	// A constructor-delegation statement calls the constructed class's `new`: `super(…)`
	// names the declared superclass, printing bare exactly as a JDK construction does
	// elsewhere (`IllegalStateException::new(…)`); `this(…)` names the item's own struct.
	@Test
	public void canPrintConstructorDelegationAsANewCall() {
		Java2Rust.assertConversion(
			"""
				public class Blown extends RuntimeException {
					Blown(String message) {
						super(message);
						this.hashCode();
					}
				}
				""", """
				pub struct Blown {
					base: java::lang::RuntimeException,
				}
				
				impl Blown {
					fn new(message: &java::lang::String) -> crate::Blown {
						let mut self_ = Blown {
							base: RuntimeException::new(message),
						};
				
						self_.hashCode();
						self_
					}
				}
				
				impl java::io::Serializable for Blown {}""");
	}

}
