//! Runtime-agnostic async timeout over [`KdcTransport::sleep`].

use std::future::{poll_fn, Future};
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

use crate::KdcTransport;

pub(crate) async fn with_timeout<T, F>(dur: Duration, fut: F) -> Option<F::Output>
where
    T: KdcTransport + ?Sized,
    F: Future,
{
    let mut work = pin!(fut);
    let mut sleep = pin!(None);

    poll_fn(|cx| {
        if let Poll::Ready(out) = work.as_mut().poll(cx) {
            return Poll::Ready(Some(out));
        }
        if sleep.is_none() {
            sleep.set(Some(T::sleep(dur)));
        }
        if sleep
            .as_mut()
            .as_pin_mut()
            .expect("sleep initialized above")
            .poll(cx)
            .is_ready()
        {
            return Poll::Ready(None);
        }
        Poll::Pending
    })
    .await
}
