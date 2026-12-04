---
title: "NSLocale.LanguageDirection"
path: /documentation/foundation/nslocale/languagedirection
url: https://developer.apple.com/documentation/foundation/nslocale/languagedirection
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLocale.LanguageDirection

*Enumeration*

The directions that a language may take across a page of text.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum LanguageDirection
```

## Overview

Use these constants with the methods [`lineDirection(forLanguage:)`](linedirection(forlanguage_)~789d1e.md) and [`characterDirection(forLanguage:)`](characterdirection(forlanguage_)~25cc02.md).

## Topics

### Constants

- [`NSLocale.LanguageDirection.unknown`](languagedirection/unknown.md) — The direction of the language is unknown.
- [`NSLocale.LanguageDirection.leftToRight`](languagedirection/lefttoright.md) — The language direction is from left to right.
- [`NSLocale.LanguageDirection.rightToLeft`](languagedirection/righttoleft.md) — The language direction is from right to left.
- [`NSLocale.LanguageDirection.topToBottom`](languagedirection/toptobottom.md) — The language direction is from top to bottom.
- [`NSLocale.LanguageDirection.bottomToTop`](languagedirection/bottomtotop.md) — The language direction is from bottom to top.

### Initializers

- [`init(rawValue:)`](languagedirection/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting line and character direction for a language

- [`characterDirection(forLanguage:)`](../locale/characterdirection(forlanguage_)~25cc02.md) — Returns the character direction for a specified language code. *(deprecated)*
- [`lineDirection(forLanguage:)`](../locale/linedirection(forlanguage_)~789d1e.md) — Returns the line direction for a specified language code. *(deprecated)*
- [`Locale.LanguageDirection`](../locale/languagedirection.md) — An alias for the standard set of language directions.
