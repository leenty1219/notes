---
title: "dataReadiness"
path: /documentation/coremedia/cmsamplebuffer/datareadiness-swift.property
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/datareadiness-swift.property
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# dataReadiness

*Instance Property*

A value that indicates the status of the data the sample buffer contains.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var dataReadiness: CMSampleBuffer.DataReadiness { get }
```

## See Also

### Determining Readiness

- [`setDataReadiness(_:)`](setdatareadiness(__)~1c3c72.md) — Sets the status of the sample buffer’s data.
- [`CMSampleBuffer.DataReadiness`](datareadiness-swift.enum.md) — Constants that indicate the readiness of a sample buffer’s data.
- [`makeDataReady()`](makedataready().md) — Makes the sample buffer’s data ready for use by calling its handler closure.
- [`trackDataReadiness(_:)`](trackdatareadiness(__)~e05e11.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
