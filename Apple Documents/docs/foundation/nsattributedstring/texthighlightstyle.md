---
title: "NSAttributedString.TextHighlightStyle"
path: /documentation/foundation/nsattributedstring/texthighlightstyle
url: https://developer.apple.com/documentation/foundation/nsattributedstring/texthighlightstyle
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# NSAttributedString.TextHighlightStyle

*Structure*

Constants that specify the type of highlight to apply to text.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct TextHighlightStyle
```

## Overview

Use an [`NSAttributedString.TextHighlightStyle`](texthighlightstyle.md) structure as the value of the [`textHighlightStyle`](key/texthighlightstyle.md) attribute. That attribute applies a highlight to the text to emphasize it. The highlight contributes a background color and a contrasting foreground color to the text.

## Topics

### Getting the highlight styles

- [`default`](texthighlightstyle/default.md) — The default highlight style to apply to text.

### Creating a highlight style

- [`init(_:)`](texthighlightstyle/init(__)~00a2b9.md)
- [`init(rawValue:)`](texthighlightstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting text content attributes

- [`NSAttributedString.Key`](key.md) — The attributes you apply to ranges of characters in an attributed string.
- [`NSAttributedString.TextHighlightColorScheme`](texthighlightcolorscheme.md) — Constants that specify the highlight color to use with the text.
- [`NSAttributedString.TextEffectStyle`](texteffectstyle.md) — Constants for the type of effect to apply to the text.
- [`NSAttributedString.SpellingState`](spellingstate.md) — Constants for the spelling state attribute key.
- [`NSUnderlineStyle`](../../uikit/nsunderlinestyle.md) — Constants for the underline style and strikethrough style attribute keys.
- [`NSWritingDirectionFormatType`](../../uikit/nswritingdirectionformattype.md) — Constants for the writing direction attribute key.
