---
title: "CVPixelBufferPoolFlushFlags"
path: /documentation/corevideo/cvpixelbufferpoolflushflags
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolflushflags
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPixelBufferPoolFlushFlags

*Structure*

The flags to pass to flush the pool.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVPixelBufferPoolFlushFlags
```

## Topics

### Type Properties

- [`excessBuffers`](cvpixelbufferpoolflushflags/excessbuffers.md) — The value to pass to flush all unused buffers regardless of age.

### Initializers

- [`init(rawValue:)`](cvpixelbufferpoolflushflags/init(rawvalue_)~856649.md) — Creates a pixel buffer pool flush flags set with the options flags that you specify.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Data types

- [`CVPixelBufferPool`](cvpixelbufferpool.md) — A reference to a pixel buffer pool object.
