---
title: "traitCondensed"
path: /documentation/coretext/ctfontsymbolictraits/traitcondensed
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/traitcondensed
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# traitCondensed

*Type Property*

The font typestyle is condensed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var traitCondensed: CTFontSymbolicTraits { get }
```

## Discussion

Additional detail is available via [`kCTFontWidthTrait`](../kctfontwidthtrait.md).

> **Important**
>
>  [`expandedTrait`](expandedtrait.md) and [`condensedTrait`](condensedtrait.md) are mutually exclusive.

## See Also

### Related Documentation

- [`kCTFontWidthTrait`](../kctfontwidthtrait.md) — The normalized proportion (width condense or expand) trait from the font traits dictionary.

### Symbolic Traits

- [`traitItalic`](traititalic.md) — The font typestyle is italic.
- [`traitBold`](traitbold.md) — The font typestyle is boldface.
- [`traitExpanded`](traitexpanded.md) — The font typestyle is expanded.
- [`traitMonoSpace`](traitmonospace.md) — The font uses fixed-pitch glyphs if available.
- [`traitVertical`](traitvertical.md) — The font uses vertical glyph variants and metrics.
- [`traitUIOptimized`](traituioptimized.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary.
- [`traitColorGlyphs`](traitcolorglyphs.md) — The font contains color glyphs.
- [`traitComposite`](traitcomposite.md) — The font is in Composite Font Reference format.
- [`traitClassMask`](traitclassmask.md) — Mask for the font class.
