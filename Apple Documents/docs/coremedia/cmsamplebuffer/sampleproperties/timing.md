---
title: "timing"
path: /documentation/coremedia/cmsamplebuffer/sampleproperties/timing
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampleproperties/timing
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# timing

*Instance Property*

Timing information of the sample.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var timing: CMSampleTimingInfo
```

## Discussion

Set to [`invalid`](../../cmsampletiminginfo/invalid.md) if unknown. Individual fields may be set to [`invalid`](../../cmtime/invalid.md) if unknown.
