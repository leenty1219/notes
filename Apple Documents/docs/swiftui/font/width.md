---
title: "Font.Width"
path: /documentation/swiftui/font/width
url: https://developer.apple.com/documentation/swiftui/font/width
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Font.Width

*Structure*

A width to use for fonts that have multiple widths.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct Width
```

## Topics

### Getting standard font widths

- [`compressed`](width/compressed.md)
- [`condensed`](width/condensed.md)
- [`expanded`](width/expanded.md)
- [`standard`](width/standard.md)

### Creating an explicit font width

- [`init(_:)`](width/init(__)~00a2b9.md)

### Accessing the width’s value

- [`value`](width/value.md)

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
- [`leading(_:)`](leading(__)~32fc7a.md) — Adjusts the line spacing of a font.
- [`Font.Leading`](leading.md) — A line spacing adjustment that you can apply to a font.
