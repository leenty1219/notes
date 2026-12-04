---
title: "kCTFontDownloadedAttribute"
path: /documentation/coretext/kctfontdownloadedattribute
url: https://developer.apple.com/documentation/coretext/kctfontdownloadedattribute
kind: var
module: Core Text
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontDownloadedAttribute

*Global Variable*

The download state.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontDownloadedAttribute: CFString
```

## Discussion

The value associated with this key is a [`CFBoolean`](../corefoundation/cfboolean.md).  If it is [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md), corresponding Font Asset has been downloaded.

> **Note**
>
>  It may still be necessary to call appropriate API in order to use the font in the Font Asset.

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
