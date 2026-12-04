---
title: "AttributeScopes.CoreTextAttributes.TextAlignmentAttribute"
path: /documentation/foundation/attributescopes/coretextattributes/textalignmentattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/coretextattributes/textalignmentattribute
kind: enum
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributeScopes.CoreTextAttributes.TextAlignmentAttribute

*Enumeration*

An attribute defining the explicit horizontal alignment of a paragraph.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@frozen enum TextAlignmentAttribute
```

## Overview

> **Important**
>
> Note that this attribute is not for usage with CoreText APIs directly, but exposed to give other frameworks common vocabulary to express the text alignment concept as defined by CoreText in Swift. For more details, see [`AttributeScopes.CoreTextAttributes`](../coretextattributes.md).

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
