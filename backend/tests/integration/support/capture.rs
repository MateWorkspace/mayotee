use std::{collections::HashMap, sync::Mutex, time::Duration};

use backend::domain::{
    contracts::{
        messaging::{
            EmailVerificationMailer, MessagingFuture, PasswordResetMailer,
            PasswordResetMessagingFuture,
        },
        storage::{AvatarStorage, StorageFuture},
    },
    models::{AppContext, StorageError},
};

#[derive(Clone, Debug)]
pub struct CapturedCode {
    pub to: String,
    pub code: String,
    pub expires_in: Duration,
}

#[derive(Default)]
struct MailState {
    verification: Vec<CapturedCode>,
    reset: Vec<CapturedCode>,
}

#[derive(Default)]
pub struct CaptureEmails {
    state: Mutex<MailState>,
}

impl CaptureEmails {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn last_verification_code(&self) -> CapturedCode {
        self.state
            .lock()
            .unwrap()
            .verification
            .last()
            .cloned()
            .expect("a verification email should have been captured")
    }

    pub fn last_reset_code(&self) -> CapturedCode {
        self.state
            .lock()
            .unwrap()
            .reset
            .last()
            .cloned()
            .expect("a password reset email should have been captured")
    }
}

impl EmailVerificationMailer for CaptureEmails {
    fn is_configured(&self) -> bool {
        true
    }

    fn send_code<'a>(
        &'a self,
        _context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> MessagingFuture<'a, ()> {
        let captured = CapturedCode {
            to: to.to_owned(),
            code: code.to_owned(),
            expires_in,
        };
        Box::pin(async move {
            self.state.lock().unwrap().verification.push(captured);
            Ok(())
        })
    }
}

impl PasswordResetMailer for CaptureEmails {
    fn is_configured(&self) -> bool {
        true
    }

    fn send_code<'a>(
        &'a self,
        _context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> PasswordResetMessagingFuture<'a, ()> {
        let captured = CapturedCode {
            to: to.to_owned(),
            code: code.to_owned(),
            expires_in,
        };
        Box::pin(async move {
            self.state.lock().unwrap().reset.push(captured);
            Ok(())
        })
    }
}

#[derive(Default)]
struct AvatarState {
    objects: HashMap<String, Vec<u8>>,
}

#[derive(Default)]
pub struct CaptureAvatar {
    state: Mutex<AvatarState>,
}

impl CaptureAvatar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn objects(&self) -> HashMap<String, Vec<u8>> {
        self.state.lock().unwrap().objects.clone()
    }
}

impl AvatarStorage for CaptureAvatar {
    fn configured(&self) -> bool {
        true
    }

    fn store<'a>(
        &'a self,
        _context: &'a AppContext,
        key: &'a str,
        content: Vec<u8>,
    ) -> StorageFuture<'a, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            self.state.lock().unwrap().objects.insert(key, content);
            Ok(())
        })
    }

    fn remove<'a>(&'a self, _context: &'a AppContext, key: &'a str) -> StorageFuture<'a, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            if self.state.lock().unwrap().objects.remove(&key).is_some() {
                Ok(())
            } else {
                Err(StorageError::RemoveFailed)
            }
        })
    }

    fn presigned_url<'a>(
        &'a self,
        _context: &'a AppContext,
        key: &'a str,
    ) -> StorageFuture<'a, String> {
        let key = key.to_owned();
        Box::pin(async move { Ok(format!("https://capture.test/{key}")) })
    }
}
