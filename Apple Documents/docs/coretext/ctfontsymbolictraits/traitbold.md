---
title: "traitBold"
path: /documentation/coretext/ctfontsymbolictraits/traitbold
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/traitbold
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# traitBold

*Type Property*

The font typestyle is boldface.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var traitBold: CTFontSymbolicTraits { get }
```

## Discussion

Additional detail is available via [`kCTFontWeightTrait`](../kctfontweighttrait.md).

## See Also

### Related Documentation

- [`kCTFontWeightTrait`](../kctfontweighttrait.md) — The normalized weight trait from the font traits dictionary.

### Symbolic Traits

- [`traitItalic`](traititalic.md) — The font typestyle is italic.
- [`traitExpanded`](traitexpanded.md) — The font typestyle is expanded.
- [`traitCondensed`](traitcondensed.md) — The font typestyle is condensed.
- [`traitMonoSpace`](traitmonospace.md) — The font uses fixed-pitch glyphs if available.
- [`traitVertical`](traitvertical.md) — The font uses vertical glyph variants and metrics.
- [`traitUIOptimized`](traituioptimized.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary.
- [`traitColorGlyphs`](traitcolorglyphs.md) — The font contains color glyphs.
- [`traitComposite`](traitcomposite.md) — The font is in Composite Font Reference format.
- [`traitClassMask`](traitclassmask.md) — Mask for the font class.
