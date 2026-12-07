---
title: "CVPixelFormatDescription.Registry"
path: /documentation/corevideo/cvpixelformatdescription/registry
url: https://developer.apple.com/documentation/corevideo/cvpixelformatdescription/registry
kind: class
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelFormatDescription.Registry

*Class*

Registry of all pixel formats.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final class Registry
```

## Topics

### Instance Properties

- [`formatDescriptions`](registry/formatdescriptions.md) — Get all registered pixel format descriptions.

### Instance Methods

- [`register(_:)`](registry/register(__)~062201.md) — Register a new pixel format with CoreVideo.

### Subscripts

- [`subscript(_:)`](registry/subscript(__)~a99b68.md) — Get the pixel format description for specified format.

### Type Properties

- [`shared`](registry/shared.md) — Global pixel format registry.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
