---
title: "NSAttributedString.TextHighlightColorScheme"
path: /documentation/foundation/nsattributedstring/texthighlightcolorscheme
url: https://developer.apple.com/documentation/foundation/nsattributedstring/texthighlightcolorscheme
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# NSAttributedString.TextHighlightColorScheme

*Structure*

Constants that specify the highlight color to use with the text.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct TextHighlightColorScheme
```

## Overview

Use an [`NSAttributedString.TextHighlightColorScheme`](texthighlightcolorscheme.md) structure as the value of the [`textHighlightColorScheme`](key/texthighlightcolorscheme.md) attribute. That attribute specifies which color to use when drawing the highlight on the text. This attribute specifies only the color option. To display the highlight itself, add the [`textHighlightStyle`](key/texthighlightstyle.md) attribute to the text.

## Topics

### Getting the color schemes

- [`default`](texthighlightcolorscheme/default.md) — The default system highlight color.
- [`blue`](texthighlightcolorscheme/blue.md) — A blue highlight color.
- [`mint`](texthighlightcolorscheme/mint.md) — A mint green highlight color.
- [`orange`](texthighlightcolorscheme/orange.md) — An orange highlight color.
- [`pink`](texthighlightcolorscheme/pink.md) — A pink highlight color.
- [`purple`](texthighlightcolorscheme/purple.md) — A purple highlight color.

### Creating a color scheme

- [`init(_:)`](texthighlightcolorscheme/init(__)~00a2b9.md)
- [`init(rawValue:)`](texthighlightcolorscheme/init(rawvalue_)~856649.md)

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
- [`NSAttributedString.TextEffectStyle`](texteffectstyle.md) — Constants for the type of effect to apply to the text.
- [`NSAttributedString.SpellingState`](spellingstate.md) — Constants for the spelling state attribute key.
- [`NSUnderlineStyle`](../../uikit/nsunderlinestyle.md) — Constants for the underline style and strikethrough style attribute keys.
- [`NSWritingDirectionFormatType`](../../uikit/nswritingdirectionformattype.md) — Constants for the writing direction attribute key.
