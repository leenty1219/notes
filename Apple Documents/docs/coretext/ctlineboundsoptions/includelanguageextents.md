---
title: "includeLanguageExtents"
path: /documentation/coretext/ctlineboundsoptions/includelanguageextents
url: https://developer.apple.com/documentation/coretext/ctlineboundsoptions/includelanguageextents
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# includeLanguageExtents

*Type Property*

An option to include additional space based on common glyph sequences for various languages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var includeLanguageExtents: CTLineBoundsOptions { get }
```

## Discussion

Use the result of this option when drawing to avoid clipping that the typographic bounds may cause. This option doesn’t have an effect when you use it with [`useGlyphPathBounds`](useglyphpathbounds.md).

## See Also

### Line Bounds Options

- [`excludeTypographicLeading`](excludetypographicleading.md) — An option to exclude typographic leading.
- [`excludeTypographicShifts`](excludetypographicshifts.md) — An option to ignore cross-stream shifts due to positioning, such as kerning or baseline alignment.
- [`useGlyphPathBounds`](useglyphpathbounds.md) — An option to use glyph path bounds rather than the default typographic bounds.
- [`useHangingPunctuation`](usehangingpunctuation.md) — An option to enable hanging punctuation.
- [`useOpticalBounds`](useopticalbounds.md) — An option to use optical bounds.
