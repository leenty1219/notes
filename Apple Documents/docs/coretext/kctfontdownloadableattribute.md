---
title: "kCTFontDownloadableAttribute"
path: /documentation/coretext/kctfontdownloadableattribute
url: https://developer.apple.com/documentation/coretext/kctfontdownloadableattribute
kind: var
module: Core Text
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontDownloadableAttribute

*Global Variable*

The font downloadable state.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontDownloadableAttribute: CFString
```

## Discussion

The value associated with this key is a [`CFBoolean`](../corefoundation/cfboolean.md).  If it is [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md), Core Text attempts to download a font if necessary when matching a descriptor.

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
