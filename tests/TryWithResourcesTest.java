import org.junit.jupiter.api.Test;

public class TryWithResourcesTest {

	@Test
	public void canConvertTryWithResourcesToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() throws Exception {
						try (java.io.StringWriter c = new java.io.StringWriter()) {
							System.out.println("x");
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.lang.Exception) */ {
						let r0 = 'try0: {
							(let c: java.io.StringWriter = java.io.StringWriter::new()) System::out.println("x");
							break 'try0 Ok(());
						};
						match r0 {
							Err(e) => Err(e)?,
							Ok => (),
						}
					}
				}""");
	}

}
