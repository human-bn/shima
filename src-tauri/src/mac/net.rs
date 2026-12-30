use std::{
    sync::mpsc::{Receiver, Sender, channel},
    time::Duration,
};

use block2::DynBlock;
use objc2::{
    AnyThread, DefinedClass, define_class, msg_send,
    rc::Retained,
    runtime::{NSObject, NSObjectProtocol, ProtocolObject},
};
use objc2_foundation::{
    NSData, NSError, NSHTTPURLResponse, NSString, NSURL, NSURLRequest, NSURLResponse, NSURLSession,
    NSURLSessionConfiguration, NSURLSessionDataDelegate, NSURLSessionDataTask,
    NSURLSessionDelegate, NSURLSessionResponseDisposition, NSURLSessionTask,
    NSURLSessionTaskDelegate,
};

use crate::net::{Lost, Part, REST};

enum News {
    Part(Part),
    End(bool),
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = Sender<News>]
    struct Follower;

    unsafe impl NSObjectProtocol for Follower {}

    unsafe impl NSURLSessionDelegate for Follower {}

    unsafe impl NSURLSessionTaskDelegate for Follower {
        #[unsafe(method(URLSession:task:didCompleteWithError:))]
        fn ended(&self, _: &NSURLSession, _: &NSURLSessionTask, error: Option<&NSError>) {
            let _ = self.ivars().send(News::End(error.is_none()));
        }

        /// A redirect never leads from a safe address to an unsafe one.
        #[unsafe(method(URLSession:task:willPerformHTTPRedirection:newRequest:completionHandler:))]
        fn redirected(
            &self,
            _: &NSURLSession,
            _: &NSURLSessionTask,
            _: &NSHTTPURLResponse,
            request: &NSURLRequest,
            go: &DynBlock<dyn Fn(*mut NSURLRequest)>,
        ) {
            let safe = request
                .URL()
                .and_then(|address| address.scheme())
                .is_some_and(|scheme| scheme.to_string() == "https");
            let next = if safe {
                std::ptr::from_ref(request).cast_mut()
            } else {
                std::ptr::null_mut()
            };
            go.call((next,));
        }
    }

    unsafe impl NSURLSessionDataDelegate for Follower {
        #[unsafe(method(URLSession:dataTask:didReceiveResponse:completionHandler:))]
        fn answered(
            &self,
            _: &NSURLSession,
            _: &NSURLSessionDataTask,
            response: &NSURLResponse,
            go: &DynBlock<dyn Fn(NSURLSessionResponseDisposition)>,
        ) {
            let status = response
                .downcast_ref::<NSHTTPURLResponse>()
                .map_or(0, |response| response.statusCode());
            let length = u64::try_from(response.expectedContentLength()).ok();
            let part = Part::Begin {
                status: u16::try_from(status).unwrap_or_default(),
                length,
            };
            let _ = self.ivars().send(News::Part(part));
            go.call((NSURLSessionResponseDisposition::Allow,));
        }

        #[unsafe(method(URLSession:dataTask:didReceiveData:))]
        fn received(&self, _: &NSURLSession, _: &NSURLSessionDataTask, data: &NSData) {
            let _ = self.ivars().send(News::Part(Part::Data(data.to_vec())));
        }
    }
);

impl Follower {
    fn new() -> (Retained<Self>, Receiver<News>) {
        let (sender, receiver) = channel();
        let follower = Self::alloc().set_ivars(sender);
        (unsafe { msg_send![super(follower), init] }, receiver)
    }
}

/// Reads an address with the network part of macOS, which knows the proxies and the certificates of
/// the computer. It keeps no cookies and no copies.
pub fn read(address: &str, mut take: impl FnMut(Part) -> bool) -> Result<(), Lost> {
    let url = NSURL::URLWithString(&NSString::from_str(address)).ok_or(Lost)?;
    let (follower, news) = Follower::new();
    let session = unsafe {
        let settings = NSURLSessionConfiguration::ephemeralSessionConfiguration();
        settings.setTimeoutIntervalForRequest(REST.as_secs_f64());
        settings.setHTTPShouldSetCookies(false);
        NSURLSession::sessionWithConfiguration_delegate_delegateQueue(
            &settings,
            Some(ProtocolObject::from_ref(&*follower)),
            None,
        )
    };
    let task = session.dataTaskWithURL(&url);
    task.resume();
    let mut result = Err(Lost);
    while let Ok(next) = news.recv_timeout(REST + Duration::from_secs(5)) {
        match next {
            News::Part(part) => {
                if !take(part) {
                    break;
                }
            }
            News::End(fine) => {
                result = if fine { Ok(()) } else { Err(Lost) };
                break;
            }
        }
    }
    session.invalidateAndCancel();
    result
}
