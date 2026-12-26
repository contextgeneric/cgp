//! The reads of an `#[implicit(in request)]` argument: from a source passed by reference, by value,
//! and by mutable reference, through each kind of getter, and along chains.
//!
//! Every value in reach has a field of the name that is read, with another value, so a read from
//! the wrong place gives a wrong result.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::impls::{ChainGetters, CloneField, UseField};
use cgp::prelude::*;

#[derive(Clone, HasField)]
pub struct Host {
    pub name: String,
    pub port: u16,
}

#[derive(Clone, HasField)]
pub struct Server {
    pub host: Host,
    pub name: String,
    pub port: u16,
    pub alias: Option<String>,
}

#[derive(HasField)]
pub struct App {
    pub server: Server,
    pub host: Host,
    pub name: String,
    pub port: u16,
    pub alias: Option<String>,
}

fn host(name: &str, port: u16) -> Host {
    Host {
        name: name.to_owned(),
        port,
    }
}

fn app() -> App {
    App {
        server: Server {
            host: host("app-server-host", 1),
            name: "app-server".to_owned(),
            port: 2,
            alias: Some("app-server-alias".to_owned()),
        },
        host: host("app-host", 3),
        name: "app".to_owned(),
        port: 4,
        alias: Some("app-alias".to_owned()),
    }
}

fn argument() -> Server {
    Server {
        host: host("argument-host", 5),
        name: "argument".to_owned(),
        port: 6,
        alias: Some("argument-alias".to_owned()),
    }
}

#[cgp_fn]
pub fn port_by_ref(&self, server: &Server, #[implicit(in server)] port: u16) -> u16 {
    port
}

#[cgp_fn]
pub fn port_by_value(&self, server: Server, #[implicit(in server)] port: u16) -> u16 {
    port
}

#[cgp_fn]
pub fn ports_of_mut_binding(
    &self,
    mut server: Server,
    #[implicit(in server)] port: u16,
) -> (u16, u16) {
    server.port += 1;
    (port, server.port)
}

#[cgp_fn]
pub fn rename_by_mut(&self, server: &mut Server, #[implicit(in server)] port: u16) {
    server.name = format!("port-{port}");
}

// Property: for all contexts and servers, `#[implicit(in server)] port` binds the port of `server`,
//   whether `server` is a `&Server`, a `Server`, a `Server` bound as `mut server`, or a
//   `&mut Server`. The read comes before the body changes the source.
// Relies on: the postcondition of owner_of, whose three borrows these functions use.
// Reaches: the context has a `port` and a `server` with other ports.
#[test]
fn each_form_of_a_source_gives_its_own_field() {
    let mut server = argument();

    assert_eq!(app().port_by_ref(&server), 6);
    assert_eq!(app().port_by_value(server.clone()), 6);
    assert_eq!(app().ports_of_mut_binding(server.clone()), (6, 7));

    app().rename_by_mut(&mut server);
    assert_eq!(server.name, "port-6");
}

#[cgp_fn]
pub fn cloned_name(
    &self,
    server: &Server,
    #[implicit(CloneField in server)] name: String,
) -> String {
    name
}

#[cgp_fn]
pub fn renamed_name<'a>(
    &self,
    server: &'a Server,
    #[implicit(UseField<Symbol!("name")> in server)] title: &String,
) -> &'a String {
    title
}

#[cgp_fn]
pub fn nested_name<'a>(
    &self,
    server: &'a Server,
    #[implicit(ChainGetters<Product![UseField<Symbol!("host")>, UseField<Symbol!("name")>]> in server)]
    title: &String,
) -> &'a String {
    title
}

#[cgp_fn]
pub fn alias_or_name(
    &self,
    server: &Server,
    #[implicit(in server)] alias: Option<&str>,
    #[implicit(in server)] name: &str,
) -> String {
    alias.unwrap_or(name).to_owned()
}

// Property: for all contexts and servers, a getter and a conversion give the same value from a
//   source as from a context with the source's fields.
// Relies on: the getters' impls over any type with the field, and implicit_read, which does not see
//   the source.
// Reaches: the context has each field with another value.
#[test]
fn getters_and_conversions_read_from_the_source() {
    let mut server = argument();

    assert_eq!(app().cloned_name(&server), "argument");
    assert_eq!(app().renamed_name(&server), "argument");
    assert_eq!(app().nested_name(&server), "argument-host");
    assert_eq!(app().alias_or_name(&server), "argument-alias");

    server.alias = None;
    assert_eq!(app().alias_or_name(&server), "argument");
}

#[cgp_fn]
pub fn server_address(
    &self,
    #[implicit] server: &Server,
    #[implicit(in server)] host: &Host,
    #[implicit(in host)] name: &str,
    #[implicit(in host)] port: u16,
) -> String {
    format!("{name}:{port}")
}

// Property: for all contexts, a chain that starts at `self` reads each link from the one before it,
//   and two arguments can read from one link.
// Reaches: the context, its `server`, and its own `host` each have a `name` and a `port`.
#[test]
fn a_chain_from_the_context_branches_at_a_link() {
    assert_eq!(app().server_address(), "app-server-host:1");
}
