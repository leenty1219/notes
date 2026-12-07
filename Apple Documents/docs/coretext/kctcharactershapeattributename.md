---
title: "kCTCharacterShapeAttributeName"
path: /documentation/coretext/kctcharactershapeattributename
url: https://developer.apple.com/documentation/coretext/kctcharactershapeattributename
kind: var
module: Core Text
platforms: "iOS 3.2+ (deprecated 9.0), iPadOS 3.2+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# kCTCharacterShapeAttributeName

*Global Variable*

Controls glyph selection.

**Availability:** iOS 3.2+ (deprecated 9.0), iPadOS 3.2+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
let kCTCharacterShapeAttributeName: CFString
```

## Discussion

Value must be a [`CFNumber`](../corefoundation/cfnumber.md) object. Default is value is `0` (disabled). A non-zero value is interpreted as Apple Type Services `kCharacterShapeType` selector `+ 1` (see `<ATS/SFNTLayoutTypes.h>` for selectors). For example, an attribute value of `1` corresponds to `kTraditionalCharactersSelector`.

## See Also

### Constants

- [`kCTFontAttributeName`](kctfontattributename.md) — The font of the text to which this attribute applies.
- [`kCTKernAttributeName`](kctkernattributename.md) — The amount to kern the next character.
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
