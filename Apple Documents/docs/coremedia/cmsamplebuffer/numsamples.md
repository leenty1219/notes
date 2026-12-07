---
title: "numSamples"
path: /documentation/coremedia/cmsamplebuffer/numsamples
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/numsamples
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# numSamples

*Instance Property*

The number of media samples the buffer contains.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var numSamples: Int { get }
```

## Discussion

The value is `0` if an error occurs.

## See Also

### Inspecting Size Information

- [`sampleSizes()`](samplesizes().md) — Retrieves an array of sample sizes that represents each sample in a sample buffer.
- [`sampleSize(at:)`](samplesize(at_)~1e1728.md) — Returns the size of a sample in bytes.
- [`totalSampleSize`](totalsamplesize.md) — The total size in bytes of sample data in the buffer.
