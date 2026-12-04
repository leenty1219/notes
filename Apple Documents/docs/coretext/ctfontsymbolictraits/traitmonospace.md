---
title: "traitMonoSpace"
path: /documentation/coretext/ctfontsymbolictraits/traitmonospace
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/traitmonospace
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# traitMonoSpace

*Type Property*

The font uses fixed-pitch glyphs if available.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var traitMonoSpace: CTFontSymbolicTraits { get }
```

## Discussion

The font may have multiple glyph advances (many CJK glyphs contain two spaces).

## See Also

### Symbolic Traits

- [`traitItalic`](traititalic.md) — The font typestyle is italic.
- [`traitBold`](traitbold.md) — The font typestyle is boldface.
- [`traitExpanded`](traitexpanded.md) — The font typestyle is expanded.
- [`traitCondensed`](traitcondensed.md) — The font typestyle is condensed.
- [`traitVertical`](traitvertical.md) — The font uses vertical glyph variants and metrics.
- [`traitUIOptimized`](traituioptimized.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary.
- [`traitColorGlyphs`](traitcolorglyphs.md) — The font contains color glyphs.
- [`traitComposite`](traitcomposite.md) — The font is in Composite Font Reference format.
- [`traitClassMask`](traitclassmask.md) — Mask for the font class.
