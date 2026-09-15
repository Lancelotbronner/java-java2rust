import org.junit.jupiter.api.Test;

public class NestedTryTest {

	@Test
	public void canConvertNestedTryRethrowToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() throws IllegalStateException {
						try {
							try {
								throw new IllegalStateException();
							} catch (IllegalStateException e) {
								throw e;
							}
						} catch (IllegalStateException e) {
							System.out.println(e);
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) /* thrown(java.lang.IllegalStateException) */ {
						let r0 = 'try0: {
							let r1 = 'try1: {
								break 'try1 Err(IllegalStateException::new());
								break 'try1 Ok(());
							};
							match r1 {
								Err(e @ IllegalStateException) => {
									break 'try0 Err(e);
								},
								Err(e) => Err(e)?,
								Ok => (),
							}
							break 'try0 Ok(());
						};
						match r0 {
							Err(e @ IllegalStateException) => {
								System::out.println(e);
							},
							Err(e) => Err(e)?,
							Ok => (),
						}
					}
				}""");
	}

}
