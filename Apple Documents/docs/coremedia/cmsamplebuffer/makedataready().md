---
title: "makeDataReady()"
path: /documentation/coremedia/cmsamplebuffer/makedataready()
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/makedataready()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# makeDataReady()

*Instance Method*

Makes the sample buffer’s data ready for use by calling its handler closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func makeDataReady() throws
```

## See Also

### Determining Readiness

- [`dataReadiness`](datareadiness-swift.property.md) — A value that indicates the status of the data the sample buffer contains.
- [`setDataReadiness(_:)`](setdatareadiness(__)~1c3c72.md) — Sets the status of the sample buffer’s data.
- [`CMSampleBuffer.DataReadiness`](datareadiness-swift.enum.md) — Constants that indicate the readiness of a sample buffer’s data.
- [`trackDataReadiness(_:)`](trackdatareadiness(__)~e05e11.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
