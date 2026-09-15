import org.junit.jupiter.api.Test;

public class AnonymousClassTest {

	@Test
	public void canConvertAnonymousClassToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					Runnable r = new Runnable() {
						public void run() { System.out.println("run"); }
					};
					java.io.StringWriter w = new java.io.StringWriter(32) {
						void x() {}
					};
				}
				""", """
				pub struct A {
					r: /* Java */ java::lang::Runnable /**/ = Runnable::new() {
					pub fn run(&self) {
						System::out.println("run");
					}
				
				},
					w: /* Java */ java::io::StringWriter /**/ = java.io.StringWriter::new(32) {
					fn x(&self) {}
				
				},
				}""");
	}

}
