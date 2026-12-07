---
title: "Font.Leading"
path: /documentation/swiftui/font/leading
url: https://developer.apple.com/documentation/swiftui/font/leading
kind: enum
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# Font.Leading

*Enumeration*

A line spacing adjustment that you can apply to a font.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum Leading
```

## Overview

Apply one of the `Leading` values to a font using the [`leading(_:)`](leading(__)~32fc7a.md) method to increase or decrease the line spacing.

## Topics

### Getting leading line spacing options

- [`Font.Leading.standard`](leading/standard.md) — The font’s default line spacing.
- [`Font.Leading.loose`](leading/loose.md) — Increased line spacing.
- [`Font.Leading.tight`](leading/tight.md) — Reduced line spacing.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Styling a font

- [`bold()`](bold().md) — Adds bold or emphasized styling to the font.
- [`italic()`](italic().md) — Adds italics to the font.
- [`monospaced()`](monospaced().md) — Returns a fixed-width font from the same family as the base font.
- [`monospacedDigit()`](monospaceddigit().md) — Returns a modified font that uses fixed-width digits, while leaving other characters proportionally spaced.
- [`smallCaps()`](smallcaps().md) — Adjusts the font to enable all small capitals.
- [`lowercaseSmallCaps()`](lowercasesmallcaps().md) — Adjusts the font to enable lowercase small capitals.
- [`uppercaseSmallCaps()`](uppercasesmallcaps().md) — Adjusts the font to enable uppercase small capitals.
- [`weight(_:)`](weight(__)~3113ff.md) — Sets the weight of the font.
- [`width(_:)`](width(__)~56c989.md) — Sets the width of the font.
- [`Font.Width`](width.md) — A width to use for fonts that have multiple widths.
- [`leading(_:)`](leading(__)~32fc7a.md) — Adjusts the line spacing of a font.
