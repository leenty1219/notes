---
title: "bold()"
path: /documentation/swiftui/font/bold()
url: https://developer.apple.com/documentation/swiftui/font/bold()
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# bold()

*Instance Method*

Adds bold or emphasized styling to the font.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func bold() -> Font
```

## Discussion

For fonts created from text styles, it could mean applying emphasized styling, which does not necessarily mean the bold weight specifically, so this modifier is not to be confused with [`weight(_:)`](weight(__)~3113ff.md).

For example:

```swift
Font.body.bold()
```

will most likely get you the emphasized version of body text style, which is often in [`semibold`](weight/semibold.md) weight. While

```swift
Font.body.weight(.bold)
```

will specifically get you the body text style font in the [`bold`](weight/bold.md) weight.

## See Also

### Styling a font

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
- [`Font.Leading`](leading.md) — A line spacing adjustment that you can apply to a font.
