---
title: "timings"
path: /documentation/coremedia/cmsamplebuffer/samplepropertiescollection/timings
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/samplepropertiescollection/timings
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# timings

*Instance Property*

Access sample timings.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var timings: CMSampleBuffer.TimingPerSample? { get set }
```

## Discussion

When setting distinct timings, the number of entries must match [`count`](count.md).
