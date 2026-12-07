---
title: "kCTKernAttributeName"
path: /documentation/coretext/kctkernattributename
url: https://developer.apple.com/documentation/coretext/kctkernattributename
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTKernAttributeName

*Global Variable*

The amount to kern the next character.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTKernAttributeName: CFString
```

## Discussion

The value associated with this attribute must be a [`CFNumber`](../corefoundation/cfnumber.md) float. Default is standard kerning. The kerning attribute indicates how many points the following character should be shifted from its default offset as defined by the current character’s font in points: a positive kern indicates a shift farther away from and a negative kern indicates a shift closer to the current character. If this attribute is not present, standard kerning is used. If this attribute is set to `0.0`, no kerning is done at all.

## See Also

### Constants

- [`kCTCharacterShapeAttributeName`](kctcharactershapeattributename.md) — Controls glyph selection. *(deprecated)*
- [`kCTFontAttributeName`](kctfontattributename.md) — The font of the text to which this attribute applies.
- [`kCTLigatureAttributeName`](kctligatureattributename.md) — The type of ligatures to use.
- [`kCTForegroundColorAttributeName`](kctforegroundcolorattributename.md) — The foreground color of the text to which this attribute applies.
- [`kCTForegroundColorFromContextAttributeName`](kctforegroundcolorfromcontextattributename.md) — Sets a foreground color using the context’s fill color.
- [`kCTParagraphStyleAttributeName`](kctparagraphstyleattributename.md) — The paragraph style of the text to which this attribute applies.
- [`kCTStrokeWidthAttributeName`](kctstrokewidthattributename.md) — The stroke width.
- [`kCTStrokeColorAttributeName`](kctstrokecolorattributename.md) — The stroke color.
- [`kCTSuperscriptAttributeName`](kctsuperscriptattributename.md) — Controls vertical text positioning.
- [`kCTUnderlineColorAttributeName`](kctunderlinecolorattributename.md) — The underline color.
- [`kCTUnderlineStyleAttributeName`](kctunderlinestyleattributename.md) — The style of underlining, to be applied at render time, for the text to which this attribute applies.
- [`kCTVerticalFormsAttributeName`](kctverticalformsattributename.md) — The orientation of the glyphs in the text to which this attribute applies.
- [`kCTGlyphInfoAttributeName`](kctglyphinfoattributename.md) — The glyph info object to apply to the text associated with this attribute.
- [`kCTRunDelegateAttributeName`](kctrundelegateattributename.md) — The run-delegate object to apply to an attribute range of the string.
- [`kCTBaselineOffsetAttributeName`](kctbaselineoffsetattributename.md) — Vertical offset for text position.
