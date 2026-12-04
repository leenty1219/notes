---
title: "traitItalic"
path: /documentation/coretext/ctfontsymbolictraits/traititalic
url: https://developer.apple.com/documentation/coretext/ctfontsymbolictraits/traititalic
kind: property
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# traitItalic

*Type Property*

The font typestyle is italic.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var traitItalic: CTFontSymbolicTraits { get }
```

## Discussion

Additional detail is available via [`kCTFontSlantTrait`](../kctfontslanttrait.md).

## See Also

### Related Documentation

- [`kCTFontSlantTrait`](../kctfontslanttrait.md) — The normalized slant angle from the font traits dictionary.

### Symbolic Traits

- [`traitBold`](traitbold.md) — The font typestyle is boldface.
- [`traitExpanded`](traitexpanded.md) — The font typestyle is expanded.
- [`traitCondensed`](traitcondensed.md) — The font typestyle is condensed.
- [`traitMonoSpace`](traitmonospace.md) — The font uses fixed-pitch glyphs if available.
- [`traitVertical`](traitvertical.md) — The font uses vertical glyph variants and metrics.
- [`traitUIOptimized`](traituioptimized.md) — The font synthesizes appropriate attributes for user interface rendering, such as control titles, if necessary.
- [`traitColorGlyphs`](traitcolorglyphs.md) — The font contains color glyphs.
- [`traitComposite`](traitcomposite.md) — The font is in Composite Font Reference format.
- [`traitClassMask`](traitclassmask.md) — Mask for the font class.
