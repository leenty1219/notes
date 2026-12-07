---
title: "monoSpaceTrait"
path: /documentation/coretext/ctfontsymbolictraits/monospacetrait
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/monospacetrait
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# monoSpaceTrait

*Type Property*

The font uses fixed-pitch glyphs if available.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var monoSpaceTrait: CTFontSymbolicTraits { get }
```

## Discussion

The font may have multiple glyph advances (many CJK glyphs contain two spaces).

## See Also

### Deprecated Constants

- [`italicTrait`](italictrait.md) — The font typestyle is italic. *(deprecated)*
- [`boldTrait`](boldtrait.md) — The font typestyle is boldface. *(deprecated)*
- [`expandedTrait`](expandedtrait.md) — The font typestyle is expanded. *(deprecated)*
- [`condensedTrait`](condensedtrait.md) — The font typestyle is condensed. *(deprecated)*
- [`verticalTrait`](verticaltrait.md) — The font uses vertical glyph variants and metrics. *(deprecated)*
- [`uiOptimizedTrait`](uioptimizedtrait.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary. *(deprecated)*
- [`colorGlyphsTrait`](colorglyphstrait.md) — The font contains color glyphs. *(deprecated)*
- [`compositeTrait`](compositetrait.md) — The font is in Composite Font Reference format. *(deprecated)*
- [`classMaskTrait`](classmasktrait.md) — Mask for the font class. *(deprecated)*
