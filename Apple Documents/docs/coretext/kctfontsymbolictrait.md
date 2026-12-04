---
title: "kCTFontSymbolicTrait"
path: /documentation/coretext/kctfontsymbolictrait
url: https://developer.apple.com/documentation/coretext/kctfontsymbolictrait
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontSymbolicTrait

*Global Variable*

The symbolic traits value from the font traits dictionary.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontSymbolicTrait: CFString
```

## Discussion

The value is returned as a [`CFNumber`](../corefoundation/cfnumber.md) object.

## See Also

### Related Documentation

- [`CTFontSymbolicTraits`](ctfontsymbolictraits.md) — The symbolic representation of stylistic font attributes.

### Font Trait Keys

- [`kCTFontWeightTrait`](kctfontweighttrait.md) — The normalized weight trait from the font traits dictionary.
- [`kCTFontWidthTrait`](kctfontwidthtrait.md) — The normalized proportion (width condense or expand) trait from the font traits dictionary.
- [`kCTFontSlantTrait`](kctfontslanttrait.md) — The normalized slant angle from the font traits dictionary.
