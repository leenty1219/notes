---
title: "totalSampleSize"
path: /documentation/coremedia/cmsamplebuffer/totalsamplesize
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/totalsamplesize
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# totalSampleSize

*Instance Property*

The total size in bytes of sample data in the buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var totalSampleSize: Int { get }
```

## Discussion

If a sample buffer doesn’t contain same sizes, the value of this property is `0`.

## See Also

### Inspecting Size Information

- [`numSamples`](numsamples.md) — The number of media samples the buffer contains.
- [`sampleSizes()`](samplesizes().md) — Retrieves an array of sample sizes that represents each sample in a sample buffer.
- [`sampleSize(at:)`](samplesize(at_)~1e1728.md) — Returns the size of a sample in bytes.
