---
title: "NSAttributedString.TextLayoutSectionKey"
path: /documentation/foundation/nsattributedstring/textlayoutsectionkey
url: https://developer.apple.com/documentation/foundation/nsattributedstring/textlayoutsectionkey
kind: struct
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAttributedString.TextLayoutSectionKey

*Structure*

Constants for the text layout sections document attribute key.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct TextLayoutSectionKey
```

## Overview

Use these constants as values for the [`textLayoutSections`](documentattributekey/textlayoutsections.md) key in the document attributes dictionary.

## Topics

### Getting keys for text layouts

- [`orientation`](textlayoutsectionkey/orientation.md) — The orientation of the text.
- [`range`](textlayoutsectionkey/range.md) — The character range.

### Initializers

- [`init(rawValue:)`](textlayoutsectionkey/init(rawvalue_)~856649.md) — Creates a text layout section key with the specified raw value.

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
- [`NSAttributedString.DocumentType`](documenttype.md) — Constants for the document type document attribute key.
- [`NSTextScalingType`](../../uikit/nstextscalingtype.md) — Constants that specify the text scaling.
