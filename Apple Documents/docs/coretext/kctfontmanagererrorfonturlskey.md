---
title: "kCTFontManagerErrorFontURLsKey"
path: /documentation/coretext/kctfontmanagererrorfonturlskey
url: https://developer.apple.com/documentation/coretext/kctfontmanagererrorfonturlskey
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontManagerErrorFontURLsKey

*Global Variable*

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontManagerErrorFontURLsKey: CFString
```

## Discussion

User info key to be used with CFError references returned from registration functions. The value associated with this key in the user info dictionary of a CFError object is a CFArray of font URLs that failed with the given error.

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
