use std::cell::RefCell;

use bifrost_core::Error;
use bifrost_core::ports::{LinkReceiver, OnLink};
use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::NSApplication;
use objc2_core_services::keyDirectObject;
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager};

const GET_URL: u32 = u32::from_be_bytes(*b"GURL");

pub struct MacosLinkReceiver;

impl LinkReceiver for MacosLinkReceiver {
    fn run(&self, on_link: OnLink) -> Result<(), Error> {
        let mtm = MainThreadMarker::new().ok_or(Error::ReceiveFailed(
            "links can only be received on the main thread".into(),
        ))?;
        let app = NSApplication::sharedApplication(mtm);
        let handler = LinkHandler::new(mtm, on_link);
        unsafe {
            NSAppleEventManager::sharedAppleEventManager()
                .setEventHandler_andSelector_forEventClass_andEventID(
                    &handler,
                    sel!(handleGetURLEvent:withReplyEvent:),
                    GET_URL,
                    GET_URL,
                );
        }
        app.run();
        Ok(())
    }
}

struct Ivars {
    on_link: RefCell<OnLink>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct LinkHandler;

    impl LinkHandler {
        #[unsafe(method(handleGetURLEvent:withReplyEvent:))]
        fn handle_get_url(&self, event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            let Some(url) = event
                .paramDescriptorForKeyword(keyDirectObject)
                .and_then(|param| param.stringValue())
            else {
                return;
            };
            (self.ivars().on_link.borrow_mut())(&url.to_string());
        }
    }
);

impl LinkHandler {
    fn new(mtm: MainThreadMarker, on_link: OnLink) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(Ivars {
            on_link: RefCell::new(on_link),
        });
        unsafe { msg_send![super(this), init] }
    }
}
