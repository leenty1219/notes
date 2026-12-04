---
title: "NSAttributedString.SpellingState"
path: /documentation/foundation/nsattributedstring/spellingstate
url: https://developer.apple.com/documentation/foundation/nsattributedstring/spellingstate
kind: enum
module: Foundation
platforms: "macOS 10.0+"
---

# NSAttributedString.SpellingState

*Enumeration*

Constants for the spelling state attribute key.

**Availability:** macOS 10.0+

```swift
enum SpellingState
```

## Overview

Use these constants as the values for the [`spellingState`](key/spellingstate.md) key.

## Topics

### Getting the spelling states

- [`NSAttributedString.SpellingState.grammar`](spellingstate/grammar.md) — Flag for grammar issues.
- [`NSAttributedString.SpellingState.spelling`](spellingstate/spelling.md) — Flag for spelling issues.

### Initializers

- [`init(rawValue:)`](spellingstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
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
- [`NSAttributedString.TextEffectStyle`](texteffectstyle.md) — Constants for the type of effect to apply to the text.
- [`NSUnderlineStyle`](../../uikit/nsunderlinestyle.md) — Constants for the underline style and strikethrough style attribute keys.
- [`NSWritingDirectionFormatType`](../../uikit/nswritingdirectionformattype.md) — Constants for the writing direction attribute key.
