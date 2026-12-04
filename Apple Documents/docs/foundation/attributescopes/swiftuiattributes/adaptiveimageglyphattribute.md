---
title: "AttributeScopes.SwiftUIAttributes.AdaptiveImageGlyphAttribute"
path: /documentation/foundation/attributescopes/swiftuiattributes/adaptiveimageglyphattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/swiftuiattributes/adaptiveimageglyphattribute
kind: enum
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AttributeScopes.SwiftUIAttributes.AdaptiveImageGlyphAttribute

*Enumeration*

A key for an adaptive image glyph inside a run of attributed text.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@frozen enum AdaptiveImageGlyphAttribute
```

## Overview

An adaptive image glyph is an inline image that flows with text and scales with the surrounding font, such as a Genmoji or a sticker that someone inserts from the keyboard. A text view draws these glyphs in place, so a string that people edit keeps them where they put them:

```
TextField("Message", text: $message)

Text(message)
```

SwiftUI sets this key as people insert glyphs, so you rarely set it yourself. Read it when you need to find the glyphs in a string, for example to strip them before you store the text somewhere that cannot represent them.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
