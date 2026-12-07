---
title: "CVPixelFormatDescription.ComponentRange"
path: /documentation/corevideo/cvpixelformatdescription/componentrange-swift.enum
url: https://developer.apple.com/documentation/corevideo/cvpixelformatdescription/componentrange-swift.enum
kind: enum
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelFormatDescription.ComponentRange

*Enumeration*

Range of colors supported by pixel components.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum ComponentRange
```

## Topics

### Enumeration Cases

- [`CVPixelFormatDescription.ComponentRange.full`](componentrange-swift.enum/full.md) — Indicates that this component represents the nominal range of values in a color component using the full range of (usually integer) values. For example, in 8 bit YCbCr formats, full range indicates that the -1.0 to 1.0 range for chroma c...
- [`CVPixelFormatDescription.ComponentRange.video`](componentrange-swift.enum/video.md) — Indicates that this component represents the nominal range of values in a color component using a reduced range of (usually integer) values. For example, in 8-bit YCbCr formats, video range indicates that a -1.0 to 1.0 range for chroma c...
- [`CVPixelFormatDescription.ComponentRange.wide`](componentrange-swift.enum/wide.md) — Indicates that this component represents the nominal range of values in a color component using a dramatically reduced range of integer values, in order to allow expression of values broadly outside the normal -1.0 to 1.0 and/or 0.0 to 1...

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
