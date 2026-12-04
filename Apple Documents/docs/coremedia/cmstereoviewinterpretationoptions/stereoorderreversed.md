---
title: "stereoOrderReversed"
path: /documentation/coremedia/cmstereoviewinterpretationoptions/stereoorderreversed
url: https://developer.apple.com/documentation/coremedia/cmstereoviewinterpretationoptions/stereoorderreversed
kind: property
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# stereoOrderReversed

*Type Property*

Changes the default ordering of eye data, switching it from left-to-right to right-to-left.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static var stereoOrderReversed: CMStereoViewInterpretationOptions { get }
```

## Discussion

Setting the [`stereoOrderReversed`](stereoorderreversed.md) flag changes interpretations of geometry and affects internal storage.

## See Also

### Stereo View Options

- [`additionalViews`](additionalviews.md) — A flag indicating that the video content contains additional views beyond the left or right eye.
