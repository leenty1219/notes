---
title: "duration"
path: /documentation/coremedia/cmreadysamplebuffer/duration-2ssr4
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer/duration-2ssr4
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# duration

*Instance Property*

The unmodified sum of the durations of all samples in the sample buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var duration: CMTime { get }
```

## Discussion

If the buffer contains out-of-presentation-order samples, any gaps in the presentation timeline are not represented in the returned duration. The calculated duration is simply the sum of all the individual sample durations.

Returns [`invalid`](../cmtime/invalid.md) if `sampleTimings` is empty or contains invalid [`duration`](../cmsampletiminginfo/duration.md).
