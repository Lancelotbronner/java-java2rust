import org.junit.jupiter.api.Test;

public class SuperThisTest {

	// D24: D7 flattening — the `base` field is deleted and superclass fields
	// are copied into the subclass struct; hierarchy traits + impl-for blocks
	// are emitted (D-T9-1/2/3). `super.m()` has no Rust lowering yet (open
	// gap; the pre-D7 pin contained the same expression).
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
					x: i32 = 1,
					y: i32 = 2,
				}

				impl crate::B for A {
					fn m(&self) -> i32 { 1 }
				}

				impl crate::A for A {
					fn m2(&self) -> i32 { super.m() + self.y }
				}""");
	}

}
