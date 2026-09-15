import org.junit.jupiter.api.Test;

public class SuperThisTest {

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
				pub struct B {
					x: i32 = 1,
				}
				
				impl B {
					fn m(&self) -> i32 {
						return 1;
					}
				}
				
				pub struct A {
					base: crate::B,
					y: i32 = 2,
				}
				
				impl A {
					fn m2(&self) -> i32 {
						return super.m() + self.y;
					}
				}""");
	}

}
