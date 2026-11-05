import org.junit.jupiter.api.Test;

public class SuperThisTest {

	// D24 (re-pinned after the D7 rollback): the subclass composes its superclass as
	// `base: crate::B`; hierarchy traits + impl-for blocks are emitted (D-T9-1/2/3) and
	// `super.m()` still has no Rust lowering (open gap; the pre-D7 pin contained
	// the same expression).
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
					x: i32 = 1,
				}

				impl crate::B for B {
					fn m(&self) -> i32 { 1 }
				}

				pub trait A: crate::B {
					fn m2(&self) -> i32;
				}

				pub struct A {
					base: crate::B,
					y: i32 = 2,
				}

				impl crate::B for A {
					fn m(&self) -> i32 { 1 }
				}

				impl crate::A for A {
					fn m2(&self) -> i32 { super.m() + self.y }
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
				pub struct Blown;

				impl Blown {
					fn new(message: &java::lang::String) -> crate::Blown {
						RuntimeException::new(message);
						self.hashCode();
					}
				}

				impl java::io::Serializable for Blown {}""");
	}

}
