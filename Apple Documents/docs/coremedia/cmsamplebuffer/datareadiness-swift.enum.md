---
title: "CMSampleBuffer.DataReadiness"
path: /documentation/coremedia/cmsamplebuffer/datareadiness-swift.enum
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/datareadiness-swift.enum
kind: enum
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBuffer.DataReadiness

*Enumeration*

Constants that indicate the readiness of a sample buffer’s data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum DataReadiness
```

## Topics

### States

- [`CMSampleBuffer.DataReadiness.notReady`](datareadiness-swift.enum/notready.md) — The media data isn’t ready to use.
- [`CMSampleBuffer.DataReadiness.ready`](datareadiness-swift.enum/ready.md) — The media data is ready to use.
- [`CMSampleBuffer.DataReadiness.failed(_:)`](datareadiness-swift.enum/failed(__)~b84328.md) — The system failed to load the media data.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining Readiness

- [`dataReadiness`](datareadiness-swift.property.md) — A value that indicates the status of the data the sample buffer contains.
- [`setDataReadiness(_:)`](setdatareadiness(__)~1c3c72.md) — Sets the status of the sample buffer’s data.
- [`makeDataReady()`](makedataready().md) — Makes the sample buffer’s data ready for use by calling its handler closure.
- [`trackDataReadiness(_:)`](trackdatareadiness(__)~e05e11.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
