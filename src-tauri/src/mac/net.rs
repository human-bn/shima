use std::{
    sync::{
        OnceLock,
        mpsc::{Receiver, Sender, channel},
    },
    time::{Duration, Instant},
};

use block2::DynBlock;
use objc2::{
    AnyThread, DefinedClass, define_class, msg_send,
    rc::Retained,
    runtime::{NSObject, NSObjectProtocol, ProtocolObject},
};
use objc2_foundation::{
    NSData, NSError, NSHTTPURLResponse, NSMutableURLRequest, NSString, NSURL, NSURLRequest,
    NSURLResponse, NSURLSession, NSURLSessionConfiguration, NSURLSessionDataDelegate,
    NSURLSessionDataTask, NSURLSessionDelegate, NSURLSessionResponseDisposition, NSURLSessionTask,
    NSURLSessionTaskDelegate, ns_string,
};

use crate::net::{Go, Lost, Part, Patience, Question, REST, Stop};

enum News {
    /// The first bytes of the question have left, so the connection is open.
    Open,
    Part(Part),
    End(bool),
}

struct Listener {
    news: Sender<News>,
    follows: bool,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = Listener]
    struct Follower;

    unsafe impl NSObjectProtocol for Follower {}

    unsafe impl NSURLSessionDelegate for Follower {}

    unsafe impl NSURLSessionTaskDelegate for Follower {
        #[unsafe(method(URLSession:task:didCompleteWithError:))]
        fn ended(&self, _: &NSURLSession, _: &NSURLSessionTask, error: Option<&NSError>) {
            self.tell(News::End(error.is_none()));
        }

        #[unsafe(method(URLSession:task:didSendBodyData:totalBytesSent:totalBytesExpectedToSend:))]
        fn sent(&self, _: &NSURLSession, _: &NSURLSessionTask, _: i64, _: i64, _: i64) {
            self.tell(News::Open);
        }

        /// A redirect never leads from a safe address to an unsafe one, and a question follows none.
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
            let next = if safe && self.ivars().follows {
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
            let wait = response
                .downcast_ref::<NSHTTPURLResponse>()
                .and_then(|response| response.valueForHTTPHeaderField(ns_string!("retry-after")))
                .and_then(|seconds| seconds.to_string().trim().parse().ok());
            self.tell(News::Part(Part::Begin {
                status: u16::try_from(status).unwrap_or_default(),
                length,
                wait,
            }));
            go.call((NSURLSessionResponseDisposition::Allow,));
        }

        #[unsafe(method(URLSession:dataTask:didReceiveData:))]
        fn received(&self, _: &NSURLSession, _: &NSURLSessionDataTask, data: &NSData) {
            self.tell(News::Part(Part::Data(data.to_vec())));
        }
    }
);

impl Follower {
    fn new(follows: bool) -> (Retained<Self>, Receiver<News>) {
        let (news, receiver) = channel();
        let follower = Self::alloc().set_ivars(Listener { news, follows });
        (unsafe { msg_send![super(follower), init] }, receiver)
    }

    fn tell(&self, news: News) {
        let _ = self.ivars().news.send(news);
    }
}

/// Reads an address with the network part of macOS, which knows the proxies and the certificates of
/// the computer. It keeps no cookies and no copies.
pub fn read(address: &str, mut take: impl FnMut(Part) -> bool) -> Result<(), Lost> {
    let url = NSURL::URLWithString(&NSString::from_str(address)).ok_or(Lost)?;
    let (follower, news) = Follower::new(true);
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
            News::Open => {}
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

/// All questions share one session, so that the second one finds an open connection.
struct Session(Retained<NSURLSession>);

unsafe impl Send for Session {}
unsafe impl Sync for Session {}

fn session() -> &'static NSURLSession {
    static SESSION: OnceLock<Session> = OnceLock::new();
    let session = SESSION.get_or_init(|| {
        let settings = NSURLSessionConfiguration::ephemeralSessionConfiguration();
        settings.setHTTPShouldSetCookies(false);
        // The time is measured here and not by the system, because signs of life are no words.
        settings.setTimeoutIntervalForRequest(LONGEST.as_secs_f64());
        settings.setTimeoutIntervalForResource(LONGEST.as_secs_f64());
        Session(NSURLSession::sessionWithConfiguration(&settings))
    });
    &session.0
}

const LONGEST: Duration = Duration::from_secs(24 * 60 * 60);

fn request(address: &str, method: &NSString) -> Option<Retained<NSMutableURLRequest>> {
    let url = NSURL::URLWithString(&NSString::from_str(address))?;
    let request = NSMutableURLRequest::requestWithURL(&url);
    request.setHTTPMethod(method);
    Some(request)
}

pub fn send(
    question: Question,
    patience: Patience,
    stop: &Stop,
    mut take: impl FnMut(Part) -> Go,
) -> Result<(), Lost> {
    let method = if question.body.is_some() {
        ns_string!("POST")
    } else {
        ns_string!("GET")
    };
    let request = request(&question.address, method).ok_or(Lost)?;
    for (name, value) in &question.headers {
        request.setValue_forHTTPHeaderField(
            Some(&NSString::from_str(value)),
            &NSString::from_str(name),
        );
    }
    if let Some(body) = question.body {
        request.setHTTPBody(Some(&NSData::from_vec(body)));
    }
    let (follower, news) = Follower::new(false);
    let task = session().dataTaskWithRequest(&request);
    task.setDelegate(Some(ProtocolObject::from_ref(&*follower)));
    let end = follower.ivars().news.clone();
    stop.on_press(move || {
        let _ = end.send(News::End(false));
    });
    task.resume();
    let mut until = Instant::now() + patience.open;
    let mut opened = false;
    let result = loop {
        let Ok(next) = news.recv_timeout(until.saturating_duration_since(Instant::now())) else {
            break Err(Lost);
        };
        let word = match next {
            News::Open => !opened,
            News::Part(part) => match take(part) {
                Go::End => break Ok(()),
                go => go == Go::Word || !opened,
            },
            News::End(fine) => break if fine { Ok(()) } else { Err(Lost) },
        };
        opened = true;
        if word {
            until = Instant::now() + patience.rest;
        }
    };
    task.cancel();
    result
}

pub fn connect(address: &str) {
    if let Some(request) = request(address, ns_string!("HEAD")) {
        let (follower, _) = Follower::new(false);
        let task = session().dataTaskWithRequest(&request);
        task.setDelegate(Some(ProtocolObject::from_ref(&*follower)));
        task.resume();
    }
}
