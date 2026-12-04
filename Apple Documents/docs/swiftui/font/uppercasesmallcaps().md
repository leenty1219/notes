---
title: "uppercaseSmallCaps()"
path: /documentation/swiftui/font/uppercasesmallcaps()
url: https://developer.apple.com/documentation/swiftui/font/uppercasesmallcaps()
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# uppercaseSmallCaps()

*Instance Method*

Adjusts the font to enable uppercase small capitals.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func uppercaseSmallCaps() -> Font
```

## Discussion

This feature turns capital characters into small capitals. It is generally used for words which would otherwise be set in all caps, such as acronyms, but which are desired in small-cap form to avoid disrupting the flow of text.

## See Also

### Styling a font

- [`bold()`](bold().md) — Adds bold or emphasized styling to the font.
- [`italic()`](italic().md) — Adds italics to the font.
- [`monospaced()`](monospaced().md) — Returns a fixed-width font from the same family as the base font.
- [`monospacedDigit()`](monospaceddigit().md) — Returns a modified font that uses fixed-width digits, while leaving other characters proportionally spaced.
- [`smallCaps()`](smallcaps().md) — Adjusts the font to enable all small capitals.
- [`lowercaseSmallCaps()`](lowercasesmallcaps().md) — Adjusts the font to enable lowercase small capitals.
- [`weight(_:)`](weight(__)~3113ff.md) — Sets the weight of the font.
- [`width(_:)`](width(__)~56c989.md) — Sets the width of the font.
- [`Font.Width`](width.md) — A width to use for fonts that have multiple widths.
- [`leading(_:)`](leading(__)~32fc7a.md) — Adjusts the line spacing of a font.
- [`Font.Leading`](leading.md) — A line spacing adjustment that you can apply to a font.
