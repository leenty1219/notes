---
title: "CVMutablePixelBuffer.Pool.Configuration"
path: /documentation/corevideo/cvmutablepixelbuffer/pool/configuration
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/pool/configuration
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVMutablePixelBuffer.Pool.Configuration

*Structure*

Configuration passed to pixel buffer pool on creation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Configuration
```

## Topics

### Initializers

- [`init(ageOutDuration:minimumBufferCount:)`](configuration/init(ageoutduration_minimumbuffercount_)~d295b6.md) — Create new configuration instance

### Instance Properties

- [`ageOutDuration`](configuration/ageoutduration.md) — Backing memory of released buffers is kept around for this duration before being freed (default is 1 second). If set to 0, the backing memory of released buffers is freed immediately.
- [`minimumBufferCount`](configuration/minimumbuffercount.md) — The pool keeps at least this many buffers alive. These buffers do not participate in the age-out mechanism.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
