---
title: "NSAttributedString.DocumentType"
path: /documentation/foundation/nsattributedstring/documenttype
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documenttype
kind: struct
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAttributedString.DocumentType

*Structure*

Constants for the document type document attribute key.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct DocumentType
```

## Overview

Use these constants as values for the [`documentType`](documentattributekey/documenttype.md) key in the document attributes dictionary.

## Topics

### Getting keys for document types

- [`docFormat`](documenttype/docformat.md) — Microsoft Word document.
- [`html`](documenttype/html.md) — Hypertext markup language (HTML) document.
- [`macSimpleText`](documenttype/macsimpletext.md) — Macintosh SimpleText document.
- [`officeOpenXML`](documenttype/officeopenxml.md) — ECMA Office Open XML text document format.
- [`openDocument`](documenttype/opendocument.md) — OASIS Open Document text document format.
- [`plain`](documenttype/plain.md) — Plain text document.
- [`rtf`](documenttype/rtf.md) — Rich text format document.
- [`rtfd`](documenttype/rtfd.md) — Rich text format with attachments document.
- [`webArchive`](documenttype/webarchive.md) — WebKit WebArchive document.
- [`wordML`](documenttype/wordml.md) — Microsoft Word XML (WordML schema) document.

### Initializers

- [`init(_:)`](documenttype/init(__)~00a2b9.md) — Creates a document type.
- [`init(rawValue:)`](documenttype/init(rawvalue_)~856649.md) — Creates a document type with the specified raw value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting document-wide attributes

- [`NSAttributedString.DocumentAttributeKey`](documentattributekey.md) — The attributes you apply to an entire document.
- [`NSAttributedString.DocumentReadingOptionKey`](documentreadingoptionkey.md) — Options for constructing an attributed string from data you read from disk.
- [HTML attributes](../html-attributes.md) — Documentwide attributes that provide control over the form of generated HTML.
- [`NSAttributedString.TextLayoutSectionKey`](textlayoutsectionkey.md) — Constants for the text layout sections document attribute key.
- [`NSTextScalingType`](../../uikit/nstextscalingtype.md) — Constants that specify the text scaling.
