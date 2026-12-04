---
title: "condensedTrait"
path: /documentation/coretext/ctfontsymbolictraits/condensedtrait
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/condensedtrait
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# condensedTrait

*Type Property*

The font typestyle is condensed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var condensedTrait: CTFontSymbolicTraits { get }
```

## Discussion

> **Important**
>
>  [`expandedTrait`](expandedtrait.md) and [`condensedTrait`](condensedtrait.md) are mutually exclusive.

Additional detail is available via [`kCTFontWidthTrait`](../kctfontwidthtrait.md).

## See Also

### Related Documentation

- [`kCTFontWidthTrait`](../kctfontwidthtrait.md) — The normalized proportion (width condense or expand) trait from the font traits dictionary.

### Deprecated Constants

- [`italicTrait`](italictrait.md) — The font typestyle is italic. *(deprecated)*
- [`boldTrait`](boldtrait.md) — The font typestyle is boldface. *(deprecated)*
- [`expandedTrait`](expandedtrait.md) — The font typestyle is expanded. *(deprecated)*
- [`monoSpaceTrait`](monospacetrait.md) — The font uses fixed-pitch glyphs if available. *(deprecated)*
- [`verticalTrait`](verticaltrait.md) — The font uses vertical glyph variants and metrics. *(deprecated)*
- [`uiOptimizedTrait`](uioptimizedtrait.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary. *(deprecated)*
- [`colorGlyphsTrait`](colorglyphstrait.md) — The font contains color glyphs. *(deprecated)*
- [`compositeTrait`](compositetrait.md) — The font is in Composite Font Reference format. *(deprecated)*
- [`classMaskTrait`](classmasktrait.md) — Mask for the font class. *(deprecated)*
