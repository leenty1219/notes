---
title: "CVMutablePixelBuffer.Pool"
path: /documentation/corevideo/cvmutablepixelbuffer/pool
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/pool
kind: class
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVMutablePixelBuffer.Pool

*Class*

Manage and recycle pixel buffer backings.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final class Pool
```

## Topics

### Structures

- [`CVMutablePixelBuffer.Pool.AllocationAttributes`](pool/allocationattributes.md) — Controls how new pixel buffers are allocated when `CVMutablePixelBuffer/Pool/mutablePixelBuffer(with:)` is called.
- [`CVMutablePixelBuffer.Pool.Configuration`](pool/configuration.md) — Configuration passed to pixel buffer pool on creation.

### Initializers

- [`init(pixelBufferAttributes:configuration:)`](pool/init(pixelbufferattributes_configuration_)~a23a8b.md) — Create a new pixel buffer pool which creates pixel buffers using `pixelBufferAttributes`.
- [`init(unsafePool:)`](pool/init(unsafepool_)~cdd700.md) — Initialize a mutable pixel buffer pool by transferring existing CVPixelBufferPool.

### Instance Properties

- [`pixelBufferAttributes`](pool/pixelbufferattributes.md) — Creation attributes for the pixel buffers created by this pool.

### Instance Methods

- [`flush(agedOutOnly:)`](pool/flush(agedoutonly_)~a1a024.md) — Frees as many buffers from the pool as possible.
- [`makeMutablePixelBuffer(_:)`](pool/makemutablepixelbuffer(__)~d28d9e.md) — This function creates a new CVMutablePixelBuffer using the pixel buffer attributes specified during pool creation.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
