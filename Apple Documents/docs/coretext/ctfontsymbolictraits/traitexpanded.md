---
title: "traitExpanded"
path: /documentation/coretext/ctfontsymbolictraits/traitexpanded
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/traitexpanded
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# traitExpanded

*Type Property*

The font typestyle is expanded.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var traitExpanded: CTFontSymbolicTraits { get }
```

## Discussion

> **Important**
>
>  [`expandedTrait`](expandedtrait.md) and [`condensedTrait`](condensedtrait.md) are mutually exclusive.

## See Also

### Symbolic Traits

- [`traitItalic`](traititalic.md) — The font typestyle is italic.
- [`traitBold`](traitbold.md) — The font typestyle is boldface.
- [`traitCondensed`](traitcondensed.md) — The font typestyle is condensed.
- [`traitMonoSpace`](traitmonospace.md) — The font uses fixed-pitch glyphs if available.
- [`traitVertical`](traitvertical.md) — The font uses vertical glyph variants and metrics.
- [`traitUIOptimized`](traituioptimized.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary.
- [`traitColorGlyphs`](traitcolorglyphs.md) — The font contains color glyphs.
- [`traitComposite`](traitcomposite.md) — The font is in Composite Font Reference format.
- [`traitClassMask`](traitclassmask.md) — Mask for the font class.
