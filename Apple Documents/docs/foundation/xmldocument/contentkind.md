---
title: "XMLDocument.ContentKind"
path: /documentation/foundation/xmldocument/contentkind
url: https://developer.apple.com/documentation/foundation/xmldocument/contentkind
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLDocument.ContentKind

*Enumeration*

Type used to define the kind of document content.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum ContentKind
```

## Overview

For possible values, see doc:xmldocument/document_content_types.

## Topics

### Enumeration Cases

- [`XMLDocument.ContentKind.html`](contentkind/html.md) — Outputs empty tags in HTML without a close tag, such as `<br>`.
- [`XMLDocument.ContentKind.text`](contentkind/text.md) — Outputs the string value of the document by extracting the string values from all text nodes.
- [`XMLDocument.ContentKind.xhtml`](contentkind/xhtml.md) — The document output is XHTML.
- [`XMLDocument.ContentKind.xml`](contentkind/xml.md) — The default type of document content type, which is XML.

### Initializers

- [`init(rawValue:)`](contentkind/init(rawvalue_)~856649.md)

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

- [Input and Output Options](../input_and_output_options.md) — Input and output options specifically intended for `NSXMLDocument` objects.
- [Document Content Types](../document-content-types.md) — Define document types.
