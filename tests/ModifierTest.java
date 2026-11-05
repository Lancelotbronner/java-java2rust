import org.junit.jupiter.api.Test;

public class ModifierTest {

	@Test
	public void canConvertAbstractClassToRust() {
		Java2Rust.assertConversion(
			"""
				public abstract class A {
					public abstract int m();
					public int n() { return 1; }
				}
				""", """
				pub struct A;
				
				impl A {
					pub fn m(&self) -> i32 {}
				
					pub fn n(&self) -> i32 {
						return 1;
					}
				}""");
	}

	@Test
	public void canConvertFinalClassToRust() {
		Java2Rust.assertConversion(
			"""
				public final class A {
					private final int x;
					public A(int x) { this.x = x; }
					public final int m(final int y) { return y; }
				}
				""", """
				pub struct A {
					x: i32,
				}
				
				impl A {
					pub fn new(x: i32) -> crate::A {
						let mut self_ = A {
							x: 0,
						};
				
						self_.x = x;
						self_
					}
				
					pub fn m(&self, y: i32) -> i32 {
						return y;
					}
				}""");
	}

	@Test
	public void canConvertAccessModifiersToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					protected int x;
					int y;
					protected void m() {}
					void n() {}
				}
				""", """
				pub struct A {
					x: i32,
					y: i32,
				}
				
				impl A {
					fn m(&self) {}
				
					fn n(&self) {}
				}""");
	}

	@Test
	public void canConvertSynchronizedToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					public synchronized int m() { return 1; }
					public int n() {
						synchronized (this) { return 1; }
					}
				}
				""", """
				pub struct A;
				
				impl A {
					pub fn m(&self) -> i32 {
						return 1;
					}
				
					pub fn n(&self) -> i32 {
						synchronized (self) {
							return 1;
						}
					}
				}""");
	}

	@Test
	public void canConvertNativeMethodToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					public native int m();
				}
				""", """
				pub struct A;
				
				impl A {
					pub fn m(&self) -> i32 {}
				}""");
	}

	@Test
	public void canConvertStrictfpToRust() {
		Java2Rust.assertConversion(
			"""
				public strictfp class A {
					public strictfp int m() { return 1; }
				}
				""", """
				pub struct A;
				
				impl A {
					pub fn m(&self) -> i32 {
						return 1;
					}
				}""");
	}

}
