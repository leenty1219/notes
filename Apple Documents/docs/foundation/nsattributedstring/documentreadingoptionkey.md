---
title: "NSAttributedString.DocumentReadingOptionKey"
path: /documentation/foundation/nsattributedstring/documentreadingoptionkey
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentreadingoptionkey
kind: struct
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAttributedString.DocumentReadingOptionKey

*Structure*

Options for constructing an attributed string from data you read from disk.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct DocumentReadingOptionKey
```

## Overview

The [`NSAttributedString.DocumentReadingOptionKey`](documentreadingoptionkey.md) type defines attributes to use when creating an attributed string from data in a file. Use these strings with methods such as [`init(data:options:documentAttributes:)`](init(data_options_documentattributes_)~28eaee.md), [`init(HTML:options:documentAttributes:)`](init(html_options_documentattributes_)~4bfcd3.md), [`init(URL:options:documentAttributes:)`](init(url_options_documentattributes_)~3a0a94.md), [`read(from:options:documentAttributes:)`](../nsmutableattributedstring/read(from_options_documentattributes_)-5mbcx~68c301.md), and [`read(from:options:documentAttributes:)`](../nsmutableattributedstring/read(from_options_documentattributes_)-54wth~6b917f.md) to specify expected details. For example, specify the [`documentType`](documentreadingoptionkey/documenttype.md) attribute to interpret the file data as a specific file format.

## Topics

### Getting the document options

- [`baseURL`](documentreadingoptionkey/baseurl.md) — The base URL for HTML documents.
- [`characterEncoding`](documentreadingoptionkey/characterencoding.md) — The string encoding.
- [`defaultAttributes`](documentreadingoptionkey/defaultattributes.md) — The default attributes to apply to plain files.
- [`documentType`](documentreadingoptionkey/documenttype.md) — The document type.
- [`fileType`](documentreadingoptionkey/filetype.md) — The file type.
- [`readAccessURL`](documentreadingoptionkey/readaccessurl.md) — The local files WebKit can access when loading content.
- [`textEncodingName`](documentreadingoptionkey/textencodingname.md) — The text encoding to use.
- [`textSizeMultiplier`](documentreadingoptionkey/textsizemultiplier.md) — The scale factor for font sizes.
- [`timeout`](documentreadingoptionkey/timeout.md) — The time, in seconds, to wait for a document to finish loading.
- [`webPreferences`](documentreadingoptionkey/webpreferences.md) — A WebPreferences object.
- [`webResourceLoadDelegate`](documentreadingoptionkey/webresourceloaddelegate.md) — An object to serve as the web resource loading delegate.

### Getting the font-scaling options

- [`sourceTextScaling`](documentreadingoptionkey/sourcetextscaling.md) — The text-scaling mode to associate with the document’s content.
- [`targetTextScaling`](documentreadingoptionkey/targettextscaling.md) — The text scaling mode to use after reading the text from disk.

### Initializers

- [`init(_:)`](documentreadingoptionkey/init(__)~00a2b9.md) — Creates a document reading option key with the specified raw value.
- [`init(rawValue:)`](documentreadingoptionkey/init(rawvalue_)~856649.md) — Creates a document reading option key with the specified raw value.

### Type Properties

- [`textKit1ListMarkerFormatDocumentOption`](documentreadingoptionkey/textkit1listmarkerformatdocumentoption.md)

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
- [HTML attributes](../html-attributes.md) — Documentwide attributes that provide control over the form of generated HTML.
- [`NSAttributedString.DocumentType`](documenttype.md) — Constants for the document type document attribute key.
- [`NSAttributedString.TextLayoutSectionKey`](textlayoutsectionkey.md) — Constants for the text layout sections document attribute key.
- [`NSTextScalingType`](../../uikit/nstextscalingtype.md) — Constants that specify the text scaling.
