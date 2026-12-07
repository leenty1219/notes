---
title: "useHangingPunctuation"
path: /documentation/coretext/ctlineboundsoptions/usehangingpunctuation
url: https://developer.apple.com/documentation/coretext/ctlineboundsoptions/usehangingpunctuation
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# useHangingPunctuation

*Type Property*

An option to enable hanging punctuation.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var useHangingPunctuation: CTLineBoundsOptions { get }
```

## Discussion

The result of this option moves standard punctuation, such as periods, commas, hyphens, dashes, quotation marks, and asterisks, into the margin of either end of text, to give the appearance of a more uniform vertical alignment. Consider using this option when the text is fully justified.

## See Also

### Line Bounds Options

- [`excludeTypographicLeading`](excludetypographicleading.md) — An option to exclude typographic leading.
- [`excludeTypographicShifts`](excludetypographicshifts.md) — An option to ignore cross-stream shifts due to positioning, such as kerning or baseline alignment.
- [`includeLanguageExtents`](includelanguageextents.md) — An option to include additional space based on common glyph sequences for various languages.
- [`useGlyphPathBounds`](useglyphpathbounds.md) — An option to use glyph path bounds rather than the default typographic bounds.
- [`useOpticalBounds`](useopticalbounds.md) — An option to use optical bounds.
