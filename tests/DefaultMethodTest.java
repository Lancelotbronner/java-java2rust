import org.junit.jupiter.api.Test;

public class DefaultMethodTest {

	@Test
	public void canConvertDefaultInterfaceMethodToRust() {
		Java2Rust.assertConversion(
			"""
				public interface I {
					void a();
					default void b() { System.out.println("b"); }
				}
				public class C implements I {
					public void a() {}
				}
				""", """
				pub trait I {
					fn a(&self);
				
					fn b(&self) {
					System::out.println("b");
				}
				}
				
				pub struct C;
				
				impl C {
					pub fn a(&self) {}
				}
				
				impl crate::I for C {}""");
	}

	@Test
	public void canConvertPrivateInterfaceMethodToRust() {
		Java2Rust.assertConversion(
			"""
				public interface I {
					default void a() { helper(); }
					private void helper() {}
				}
				""", """
				pub trait I {
					fn a(&self) {
					self.helper();
				}
				
					fn helper(&self) {}
				}""");
	}

}
