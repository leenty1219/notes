---
title: "kCTLanguageAttributeName"
path: /documentation/coretext/kctlanguageattributename
url: https://developer.apple.com/documentation/coretext/kctlanguageattributename
kind: var
module: Core Text
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTLanguageAttributeName

*Global Variable*

The name of the text language.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTLanguageAttributeName: CFString
```

## Discussion

The value of this attribute must be a [`CFString`](../corefoundation/cfstring.md) containing a language identifier conforming to [UTS #35](http://unicode.org/reports/tr35/). The default is unset. When this attribute is set to a valid identifier, it will be used to select localized glyphs (if supported by the font), and locale-specific line-breaking rules.

## See Also

### Constants

- [`ATSFONTREF_DEFINED`](atsfontref_defined.md)
- [`kBSLNIdeographicHighBaseline`](kbslnideographichighbaseline.md)
- [`kCTAdaptiveImageProviderAttributeName`](kctadaptiveimageproviderattributename.md)
- [`kCTBackgroundColorAttributeName`](kctbackgroundcolorattributename.md)
- [`kCTBaselineClassAttributeName`](kctbaselineclassattributename.md)
- [`kCTBaselineClassHanging`](kctbaselineclasshanging.md)
- [`kCTBaselineClassIdeographicCentered`](kctbaselineclassideographiccentered.md)
- [`kCTBaselineClassIdeographicHigh`](kctbaselineclassideographichigh.md)
- [`kCTBaselineClassIdeographicLow`](kctbaselineclassideographiclow.md)
- [`kCTBaselineClassMath`](kctbaselineclassmath.md)
- [`kCTBaselineClassRoman`](kctbaselineclassroman.md)
- [`kCTBaselineInfoAttributeName`](kctbaselineinfoattributename.md)
- [`kCTBaselineOriginalFont`](kctbaselineoriginalfont.md)
- [`kCTBaselineReferenceFont`](kctbaselinereferencefont.md)
- [`kCTBaselineReferenceInfoAttributeName`](kctbaselinereferenceinfoattributename.md)
