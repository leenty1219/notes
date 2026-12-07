---
title: "traitColorGlyphs"
path: /documentation/coretext/ctfontsymbolictraits/traitcolorglyphs
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/traitcolorglyphs
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# traitColorGlyphs

*Type Property*

The font contains color glyphs.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var traitColorGlyphs: CTFontSymbolicTraits { get }
```

## Discussion

Possible font tables that can contain color glyphs include ‘[sbix](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6sbix.html)’, ‘`COLR`’, and ‘`SVG_`’.

## See Also

### Symbolic Traits

- [`traitItalic`](traititalic.md) — The font typestyle is italic.
- [`traitBold`](traitbold.md) — The font typestyle is boldface.
- [`traitExpanded`](traitexpanded.md) — The font typestyle is expanded.
- [`traitCondensed`](traitcondensed.md) — The font typestyle is condensed.
- [`traitMonoSpace`](traitmonospace.md) — The font uses fixed-pitch glyphs if available.
- [`traitVertical`](traitvertical.md) — The font uses vertical glyph variants and metrics.
- [`traitUIOptimized`](traituioptimized.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary.
- [`traitComposite`](traitcomposite.md) — The font is in Composite Font Reference format.
- [`traitClassMask`](traitclassmask.md) — Mask for the font class.
