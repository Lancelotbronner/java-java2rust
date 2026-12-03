use java::util::concurrent::ExecutionException;
use java::util::concurrent::Future;
use java::util::concurrent::TimeUnit;
use java::util::concurrent::TimeoutException;
use crate::org::apache::commons::lang3::exception::unchecked_interrupted_exception::UncheckedInterruptedException;

/// An {@link Future} implementation that throws unchecked instead of checked exceptions.
/// @param <V> The result type returned by this UncheckedFuture's {@link #get()} and {@link #get(long, TimeUnit)} methods.
/// @see Future
/// @since 3.13.0
trait UncheckedFutureImpl: crate::org::apache::commons::lang3::concurrent::abstract_future_proxy::AbstractFutureProxy {}

struct UncheckedFutureImpl<V> {
	base: crate::org::apache::commons::lang3::concurrent::abstract_future_proxy::AbstractFutureProxy,
}

impl crate::org::apache::commons::lang3::concurrent::abstract_future_proxy::AbstractFutureProxy for UncheckedFutureImpl {
	fn cancel(&self, may_interrupt_if_running: bool) -> bool { self.base.future.cancel(may_interrupt_if_running) }
	fn get(&self) -> V {
		let r0 = 'try0: {
			return match self.base.get() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<InterruptedException>(e) => {
				break 'try0 Err(UncheckedInterruptedException::new(e));
			},
			Err(e) if java::lang::instance_of::<ExecutionException>(e) => {
				return Err(UncheckedExecutionException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return self.base.get()?;
			}
		}
	}
	fn get(&self) -> V {
		let r0 = 'try0: {
			return match self.base.get() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<InterruptedException>(e) => {
				break 'try0 Err(UncheckedInterruptedException::new(e));
			},
			Err(e) if java::lang::instance_of::<ExecutionException>(e) => {
				return Err(UncheckedExecutionException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return self.base.get()?;
			}
		}
	}
	/// Gets the delegate.
	/// @return the delegate.
	fn get_future(&self) -> java::util::concurrent::Future { self.base.future }
	fn is_cancelled(&self) -> bool { self.base.future.isCancelled() }
	fn is_done(&self) -> bool { self.base.future.isDone() }
}

impl UncheckedFutureImpl for UncheckedFutureImpl {

}

impl<V> UncheckedFutureImpl {
	fn new(future: &java::util::concurrent::Future) -> crate::org::apache::commons::lang3::concurrent::unchecked_future_impl::UncheckedFutureImpl {
		let mut self_ = UncheckedFutureImpl {
			base: AbstractFutureProxy::new(future),
		};
		self_
	}
}

impl<V> crate::org::apache::commons::lang3::concurrent::unchecked_future::UncheckedFuture for UncheckedFutureImpl<V> {}

impl<V> java::util::concurrent::Future for UncheckedFutureImpl<V> {}

impl<V> java::util::concurrent::Future for UncheckedFutureImpl<V> {}