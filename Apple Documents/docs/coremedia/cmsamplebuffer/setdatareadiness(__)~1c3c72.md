---
title: "setDataReadiness(_:)"
path: /documentation/coremedia/cmsamplebuffer/setdatareadiness(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/setdatareadiness(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setDataReadiness(_:)

*Instance Method*

Sets the status of the sample buffer’s data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setDataReadiness(_ newValue: CMSampleBuffer.DataReadiness) throws
```

## Parameters

- `newValue`: The new ready state.

## See Also

### Determining Readiness

- [`dataReadiness`](datareadiness-swift.property.md) — A value that indicates the status of the data the sample buffer contains.
- [`CMSampleBuffer.DataReadiness`](datareadiness-swift.enum.md) — Constants that indicate the readiness of a sample buffer’s data.
- [`makeDataReady()`](makedataready().md) — Makes the sample buffer’s data ready for use by calling its handler closure.
- [`trackDataReadiness(_:)`](trackdatareadiness(__)~e05e11.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
