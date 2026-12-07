---
title: "NSAttributedString.TextEffectStyle"
path: /documentation/foundation/nsattributedstring/texteffectstyle
url: https://developer.apple.com/documentation/foundation/nsattributedstring/texteffectstyle
kind: struct
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAttributedString.TextEffectStyle

*Structure*

Constants for the type of effect to apply to the text.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct TextEffectStyle
```

## Overview

Use this constant as the value for the [`textEffect`](key/texteffect.md) key.

## Topics

### Getting the style

- [`letterpressStyle`](texteffectstyle/letterpressstyle.md) — A graphical text effect that gives glyphs the appearance of letterpress printing, which involves pressing the type into the paper.

### Initializers

- [`init(rawValue:)`](texteffectstyle/init(rawvalue_)~856649.md)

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
- [`NSAttributedString.TextHighlightStyle`](texthighlightstyle.md) — Constants that specify the type of highlight to apply to text.
- [`NSAttributedString.TextHighlightColorScheme`](texthighlightcolorscheme.md) — Constants that specify the highlight color to use with the text.
- [`NSAttributedString.SpellingState`](spellingstate.md) — Constants for the spelling state attribute key.
- [`NSUnderlineStyle`](../../uikit/nsunderlinestyle.md) — Constants for the underline style and strikethrough style attribute keys.
- [`NSWritingDirectionFormatType`](../../uikit/nswritingdirectionformattype.md) — Constants for the writing direction attribute key.
