---
title: "sizes"
path: /documentation/coremedia/cmsamplebuffer/samplepropertiescollection/sizes
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/samplepropertiescollection/sizes
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# sizes

*Instance Property*

Access sample sizes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var sizes: CMSampleBuffer.SizePerSample? { get set }
```

## Discussion

When setting distinct sizes, the number of entries must match [`count`](count.md).
