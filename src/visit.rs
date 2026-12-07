//! Visitor pattern implementation.

use serde::de::DeserializeOwned;

use crate::{Either, Reference, ReferenceOr};

type ControlFlow = std::ops::ControlFlow<()>;

#[doc(hidden)]
trait Node: Sized {
    fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow;
    fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow;
}

/// The type behind a reference
pub enum RefKind {
    /// [SecurityScheme]
    SecurityScheme,
    /// [Link]
    Link,
    /// [Callback]
    Callback,
    /// [Schema]
    Schema,
    /// [Response]
    Response,
    /// [Parameter]
    Parameter,
    /// [Example]
    Example,
    /// [RequestBody]
    RequestBody,
    /// [Header]
    Header,
}

#[doc(hidden)]
trait Referee: DeserializeOwned {
    const KIND: RefKind;
}

impl Referee for SecurityScheme {
    const KIND: RefKind = RefKind::SecurityScheme;
}
impl Referee for Link {
    const KIND: RefKind = RefKind::Link;
}
impl Referee for Callback {
    const KIND: RefKind = RefKind::Callback;
}
impl Referee for Schema {
    const KIND: RefKind = RefKind::Schema;
}
impl Referee for Response {
    const KIND: RefKind = RefKind::Response;
}
impl Referee for Parameter {
    const KIND: RefKind = RefKind::Parameter;
}
impl Referee for Example {
    const KIND: RefKind = RefKind::Example;
}
impl Referee for RequestBody {
    const KIND: RefKind = RefKind::RequestBody;
}
impl Referee for Header {
    const KIND: RefKind = RefKind::Header;
}

impl<R: Referee> Referee for Box<R> {
    const KIND: RefKind = R::KIND;
}

impl<T> Node for Option<T>
where
    T: Node,
{
    fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow {
        match self {
            Some(node) => node.accept(v),
            None => ControlFlow::Continue(()),
        }
    }

    fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow {
        match self {
            Some(node) => node.accept_mut(v),
            None => ControlFlow::Continue(()),
        }
    }
}

impl<T> Node for Vec<T>
where
    T: Node,
{
    fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow {
        for node in self {
            node.accept(v)?;
        }
        ControlFlow::Continue(())
    }

    fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow {
        for node in self {
            node.accept_mut(v)?;
        }
        ControlFlow::Continue(())
    }
}

impl<K, T> Node for indexmap::IndexMap<K, T>
where
    T: Node,
{
    fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow {
        for node in self.values() {
            node.accept(v)?;
        }

        ControlFlow::Continue(())
    }

    fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow {
        for node in self.values_mut() {
            node.accept_mut(v)?;
        }

        ControlFlow::Continue(())
    }
}

impl<L, R> Node for Either<L, R>
where
    L: Node,
    R: Node,
{
    fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow {
        match self {
            Either::Left(node) => node.accept(v),
            Either::Right(node) => node.accept(v),
        }
    }

    fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow {
        match self {
            Either::Left(node) => node.accept_mut(v),
            Either::Right(node) => node.accept_mut(v),
        }
    }
}

impl<T> Node for Box<T>
where
    T: Node,
{
    fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow {
        (**self).accept(v)
    }

    fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow {
        (**self).accept_mut(v)
    }
}

impl<T> Node for ReferenceOr<T>
where
    T: Referee,
    T: Node,
{
    fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow {
        v.visit_reference_or(T::KIND, self)?;

        match self {
            ReferenceOr::Reference(reference) => v.visit_reference(T::KIND, reference),
            ReferenceOr::Inline(inline) => inline.accept(v),
        }
    }

    fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow {
        v.visit_reference_or(T::KIND, self)?;

        match self {
            ReferenceOr::Reference(reference) => v.visit_reference(T::KIND, reference),
            ReferenceOr::Inline(inline) => inline.accept_mut(v),
        }
    }
}

impl Node for bool {
    fn accept<V: Visit + ?Sized>(&self, _: &mut V) -> ControlFlow {
        ControlFlow::Continue(())
    }

    fn accept_mut<V: VisitMut + ?Sized>(&mut self, _: &mut V) -> ControlFlow {
        ControlFlow::Continue(())
    }
}

macro_rules! nodes {
    ($(
        $ty:ident, $visit:ident, $walk:ident, $walk_mut:ident { $($field:ident),* $(,)? }
    )*) => {
        pub trait Visit {
            $(
                fn $visit(&mut self, node: &$ty) -> ControlFlow {
                    $walk(self, node)
                }
            )*

            #[allow(unused)]
            fn visit_reference_or<T: DeserializeOwned>(&mut self, kind: RefKind, node: &ReferenceOr<T>) -> ControlFlow {
                ControlFlow::Continue(())
            }

            #[allow(unused)]
            fn visit_reference<T: DeserializeOwned>(
                &mut self,
                kind: RefKind,
                reference: &Reference<T>,
            ) -> ControlFlow {
                ControlFlow::Continue(())
            }
        }

        pub trait VisitMut {
            $(
                fn $visit(&mut self, node: &mut $ty) -> ControlFlow {
                    $walk_mut(self, node)
                }
            )*

            #[allow(unused)]
            fn visit_reference_or<T: DeserializeOwned>(&mut self, kind: RefKind, node: &mut ReferenceOr<T>) -> ControlFlow {
                ControlFlow::Continue(())
            }

            #[allow(unused)]
            fn visit_reference<T: DeserializeOwned>(
                &mut self,
                kind: RefKind,
                reference: &mut Reference<T>,
            ) -> ControlFlow {
                ControlFlow::Continue(())
            }
        }

        $(
            #[allow(unused)]
            pub fn $walk<V: Visit + ?Sized>(v: &mut V, node: &$ty) -> ControlFlow {
                $( node.$field.accept(v)?; )*
                ControlFlow::Continue(())
            }

            #[allow(unused)]
            pub fn $walk_mut<V: VisitMut + ?Sized>(v: &mut V, node: &mut $ty) -> ControlFlow {
                $( node.$field.accept_mut(v)?; )*
                ControlFlow::Continue(())
            }

            impl Node for $ty {
                fn accept<V: Visit + ?Sized>(&self, v: &mut V) -> ControlFlow {
                    v.$visit(self)
                }

                fn accept_mut<V: VisitMut + ?Sized>(&mut self, v: &mut V) -> ControlFlow {
                    v.$visit(self)
                }
            }
        )*
    };
}
use crate::document::*;

nodes! {
    OpenApi, visit_open_api, walk_open_api, walk_open_api_mut { info, servers, paths, components, security, tags, external_docs }
    Info,     visit_info,      walk_info, walk_info_mut      { contact, license }
    Server,   visit_server,    walk_server, walk_server_mut    { variables }
    ServerVariable, visit_server_variable, walk_server_variable, walk_server_variable_mut {}
    Components, visit_components, walk_components, walk_components_mut {
        schemas, responses, parameters, examples, request_bodies,
        headers, security_schemes, links, callbacks
    }
    PathItem, visit_path_item, walk_path_item, walk_path_item_mut {
        get, put, post, delete, options, head, patch, trace, servers, parameters
    }
    Operation, visit_operation, walk_operation, walk_operation_mut {
        external_docs, parameters, request_body, responses, callbacks, security, servers
    }
    Schema, visit_schema, walk_schema, walk_schema_mut {
        all_of, one_of, any_of, not, items, properties, additional_properties,
        discriminator, xml, external_docs
    }
    Paths, visit_paths, walk_paths, walk_paths_mut { paths }
    SecurityRequirement, visit_security_requirement, walk_security_requirement, walk_security_requirement_mut {}
    Tag, visit_tag, walk_tag, walk_tag_mut { external_docs }
    ExternalDocumentation, visit_external_documentation, walk_external_documentation, walk_external_documentation_mut {}
    Contact, visit_contact, walk_contact, walk_contact_mut {}
    License, visit_license, walk_license, walk_license_mut {}
    Response, visit_response, walk_response, walk_response_mut { headers, content, links }
    Responses, visit_responses, walk_responses, walk_responses_mut { default, responses }
    Header, visit_header, walk_header, walk_header_mut {}
    MediaType, visit_media_type, walk_media_type, walk_media_type_mut { schema, examples, encoding }
    Link, visit_link, walk_visit, walk_visit_mut {}
    Parameter, visit_parameter, walk_parameter, walk_parameter_mut {}
    Example, visit_example, walk_example, walk_example_mut {}
    RequestBody, visit_request_body, walk_request_body, walk_request_body_mut { content }
    Encoding, visit_encoding, walk_encoding, walk_encoding_mut { headers }
    Callback, visit_callback, walk_callback, walk_callback_mut { callbacks }
    Discriminator, visit_discriminator, walk_discriminator, walk_discriminator_mut {}
    Xml, visit_xml, walk_xml, walk_xml_mut {}
    SecurityScheme, visit_security_scheme, walk_security_scheme, walk_security_scheme_mut {}
}
