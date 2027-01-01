//! A borrowed implicit argument reads a field that itself holds a borrow, such as the `&'a str` of
//! a request over an input buffer, for a borrow of any length.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use std::borrow::Cow;

use cgp::prelude::*;

#[derive(HasField)]
pub struct Request<'a> {
    pub path: &'a str,
    pub host: Cow<'a, str>,
    pub query: Option<&'a str>,
    pub body: &'a [u8],
}

#[derive(HasField)]
pub struct Buffer<'a> {
    pub bytes: &'a mut [u8],
    pub text: &'a mut str,
}

#[cgp_fn]
pub fn target(&self, #[implicit] path: &str, #[implicit] host: &str) -> String {
    format!("{host}{path}")
}

#[cgp_fn]
pub fn query_text(&self, #[implicit] query: Option<&str>) -> Option<&str> {
    query
}

#[cgp_fn]
pub fn body_bytes(&self, #[implicit] body: &[u8]) -> &[u8] {
    body
}

#[cgp_fn]
pub fn clear_first(&mut self, #[implicit] bytes: &mut [u8]) {
    bytes[0] = 0;
}

#[cgp_fn]
pub fn shout(&mut self, #[implicit] text: &mut str) {
    text.make_ascii_uppercase();
}

#[cgp_fn]
pub fn path_of<R>(&self, request: &R, #[implicit(in request)] path: &str) -> usize {
    path.len()
}

#[cgp_fn]
#[async_trait]
pub async fn path_later(&self, #[implicit] path: &str) -> usize {
    core::future::ready(()).await;
    path.len()
}

#[cgp_module]
pub mod inspection {
    pub fn path_depth(&self, #[implicit] path: &str) -> usize {
        path.matches('/').count()
    }
}

#[cgp_component(PathPrinter)]
pub trait CanPrintPath {
    fn print_path(&self) -> String;
}

#[cgp_impl(new PrintPath)]
impl PathPrinter {
    fn print_path(&self, #[implicit] path: &str) -> String {
        format!("<{path}>")
    }
}

delegate_components! {
    <'a> Request<'a> {
        PathPrinterComponent: PrintPath,
    }
}

// Property: a context with a lifetime passes a check for every lifetime.
check_components! {
    <'a> Request<'a> {
        PathPrinterComponent,
    }
}

fn request<'a>(path: &'a str, body: &'a [u8]) -> Request<'a> {
    Request {
        path,
        host: Cow::Borrowed(path),
        query: Some(path),
        body,
    }
}

// Property: for all borrows 'a, each shared read of a field that holds a borrow for 'a lends the
// field's value. The parameters of `check_reads` make 'a shorter than `'static`.
fn check_reads(path: &str, body: &[u8]) {
    let request = request(path, body);

    assert_eq!(request.target(), format!("{path}{path}"));
    assert_eq!(request.query_text(), Some(path));
    assert_eq!(request.body_bytes(), body);
}

#[test]
fn shared_reads_accept_a_local_borrow() {
    check_reads(&String::from("/a/b"), &[1, 2]);
}

// Property: a mutable read of a field that holds a local `&mut` changes the borrowed value.
#[test]
fn mutable_reads_accept_a_local_borrow() {
    let mut bytes = [7, 8];
    let mut text = String::from("abc");

    let mut buffer = Buffer {
        bytes: &mut bytes,
        text: &mut text,
    };
    buffer.clear_first();
    buffer.shout();

    assert_eq!(bytes, [0, 8]);
    assert_eq!(text, "ABC");
}

// Property: every host of an implicit argument accepts such a field: a provider, a module, an
// `async fn`, and a read from another argument.
#[test]
fn every_host_accepts_a_local_borrow() {
    use inspection::*;

    let path = String::from("/a/b");
    let request = request(&path, &[]);

    assert_eq!(request.print_path(), "</a/b>");
    assert_eq!(request.path_depth(), 2);
    assert_eq!(().path_of(&request), 4);
    assert_eq!(futures::executor::block_on(request.path_later()), 4);
}
