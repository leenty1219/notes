---
title: "kCTFontManagerRegisteredFontsChangedNotification"
path: /documentation/coretext/kctfontmanagerregisteredfontschangednotification
url: https://developer.apple.com/documentation/coretext/kctfontmanagerregisteredfontschangednotification
kind: var
module: Core Text
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontManagerRegisteredFontsChangedNotification

*Global Variable*

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontManagerRegisteredFontsChangedNotification: CFString
```

## Discussion

This is the string to use as the notification name when subscribing to Core Text Font Manager notifications. This notification is posted when fonts are added to the font registry. The client is responsible for registered with the distributed notification center to receive notifications for changes to the session or user scopes, and with a local notification center for changes to the process scope.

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
