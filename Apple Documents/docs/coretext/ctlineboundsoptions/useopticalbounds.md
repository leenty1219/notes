---
title: "useOpticalBounds"
path: /documentation/coretext/ctlineboundsoptions/useopticalbounds
url: https://developer.apple.com/documentation/coretext/ctlineboundsoptions/useopticalbounds
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# useOpticalBounds

*Type Property*

An option to use optical bounds.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var useOpticalBounds: CTLineBoundsOptions { get }
```

## Discussion

This option overrides [`useGlyphPathBounds`](useglyphpathbounds.md).

## See Also

### Line Bounds Options

- [`excludeTypographicLeading`](excludetypographicleading.md) — An option to exclude typographic leading.
- [`excludeTypographicShifts`](excludetypographicshifts.md) — An option to ignore cross-stream shifts due to positioning, such as kerning or baseline alignment.
- [`includeLanguageExtents`](includelanguageextents.md) — An option to include additional space based on common glyph sequences for various languages.
- [`useGlyphPathBounds`](useglyphpathbounds.md) — An option to use glyph path bounds rather than the default typographic bounds.
- [`useHangingPunctuation`](usehangingpunctuation.md) — An option to enable hanging punctuation.
