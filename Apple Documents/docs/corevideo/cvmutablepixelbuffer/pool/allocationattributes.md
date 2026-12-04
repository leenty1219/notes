---
title: "CVMutablePixelBuffer.Pool.AllocationAttributes"
path: /documentation/corevideo/cvmutablepixelbuffer/pool/allocationattributes
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/pool/allocationattributes
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVMutablePixelBuffer.Pool.AllocationAttributes

*Structure*

Controls how new pixel buffers are allocated when `CVMutablePixelBuffer/Pool/mutablePixelBuffer(with:)` is called.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct AllocationAttributes
```

## Topics

### Initializers

- [`init(allocationThreshold:)`](allocationattributes/init(allocationthreshold_)~908924.md)

### Instance Properties

- [`allocationThreshold`](allocationattributes/allocationthreshold.md) — A new pixel buffer will not be allocated if the pool already has this many or more pixel buffers allocated. This does not prevent already-allocated buffers from being recycled. If this causes allocation failure, then `CVMutablePixelBuffe...

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
