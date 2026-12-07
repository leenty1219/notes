---
title: "XMLNode.Kind"
path: /documentation/foundation/xmlnode/kind-swift.enum
url: https://developer.apple.com/documentation/foundation/xmlnode/kind-swift.enum
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLNode.Kind

*Enumeration*

`NSXMLNode` declares the following constants of type NSXMLNodeKind for specifying a node’s kind in the initializer methods [`init(kind:)`](init(kind_)~412385.md) and [`init(kind:options:)`](init(kind_options_)~12436b.md):

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum Kind
```

## Topics

### Constants

- [`XMLNode.Kind.invalid`](kind-swift.enum/invalid.md) — Indicates a node object created without a valid kind being specified (as returned by the [`kind`](kind-swift.property.md) method).
- [`XMLNode.Kind.document`](kind-swift.enum/document.md) — Specifies a document node.
- [`XMLNode.Kind.element`](kind-swift.enum/element.md) — Specifies an element node.
- [`XMLNode.Kind.attribute`](kind-swift.enum/attribute.md) — Specifies an attribute node
- [`XMLNode.Kind.namespace`](kind-swift.enum/namespace.md) — Specifies a namespace node.
- [`XMLNode.Kind.processingInstruction`](kind-swift.enum/processinginstruction.md) — Specifies a processing-instruction node.
- [`XMLNode.Kind.comment`](kind-swift.enum/comment.md) — Specifies a comment node.
- [`XMLNode.Kind.text`](kind-swift.enum/text.md) — Specifies a text node.
- [`XMLNode.Kind.DTDKind`](kind-swift.enum/dtdkind.md) — Specifies a document-type declaration (DTD) node.
- [`XMLNode.Kind.entityDeclaration`](kind-swift.enum/entitydeclaration.md) — Specifies an entity-declaration node.
- [`XMLNode.Kind.attributeDeclaration`](kind-swift.enum/attributedeclaration.md) — Specifies an attribute-list declaration node.
- [`XMLNode.Kind.elementDeclaration`](kind-swift.enum/elementdeclaration.md) — Specifies an element declaration node.
- [`XMLNode.Kind.notationDeclaration`](kind-swift.enum/notationdeclaration.md) — Specifies a notation declaration node.

### Initializers

- [`init(rawValue:)`](kind-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`XMLNode.Options`](options.md) — These constants are input and output options for all `NSXMLNode` objects (unless otherwise indicated), including [`XMLDocument`](../xmldocument.md) objects. You can specify these options in the `NSXMLNode` methods [`init(kind:options:)`]...
