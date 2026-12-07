---
title: "kCTFontWidthTrait"
path: /documentation/coretext/kctfontwidthtrait
url: https://developer.apple.com/documentation/coretext/kctfontwidthtrait
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontWidthTrait

*Global Variable*

The normalized proportion (width condense or expand) trait from the font traits dictionary.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontWidthTrait: CFString
```

## Discussion

This value corresponds to the relative interglyph spacing for a given font. The value returned is a [`CFNumber`](../corefoundation/cfnumber.md) object representing a float between `-1.0` and `1.0`. The value of `0.0` corresponds to regular glyph spacing, and negative values represent condensed glyph spacing.

## See Also

### Font Trait Keys

- [`kCTFontSymbolicTrait`](kctfontsymbolictrait.md) — The symbolic traits value from the font traits dictionary.
- [`kCTFontWeightTrait`](kctfontweighttrait.md) — The normalized weight trait from the font traits dictionary.
- [`kCTFontSlantTrait`](kctfontslanttrait.md) — The normalized slant angle from the font traits dictionary.
