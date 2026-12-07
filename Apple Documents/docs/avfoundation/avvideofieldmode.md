---
title: "AVVideoFieldMode"
path: /documentation/avfoundation/avvideofieldmode
url: https://developer.apple.com/documentation/avfoundation/avvideofieldmode
kind: enum
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVVideoFieldMode

*Enumeration*

Constants that indicate which interlacing modes the connection applies to video flowing through it.

**Availability:** macOS 10.7+

```swift
enum AVVideoFieldMode
```

## Overview

The values apply to the [`videoFieldMode`](avcaptureconnection/videofieldmode.md) property.

## Topics

### Constants

- [`AVVideoFieldMode.both`](avvideofieldmode/both.md) — A value that indicates that a video connection passes both the top and bottom video fields.
- [`AVVideoFieldMode.topOnly`](avvideofieldmode/toponly.md) — A value that indicates that a video connection only passes the top video field.
- [`AVVideoFieldMode.bottomOnly`](avvideofieldmode/bottomonly.md) — A value that indicates that a video connection only passes the bottom video field.
- [`AVVideoFieldMode.deinterlace`](avvideofieldmode/deinterlace.md) — A value that indicates that a video connection deinterlaces the top and bottom video fields.

### Initializers

- [`init(rawValue:)`](avvideofieldmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Interlacing video

- [`isVideoFieldModeSupported`](avcaptureconnection/isvideofieldmodesupported.md) — A Boolean value that indicates whether the connection supports setting a video field mode.
- [`videoFieldMode`](avcaptureconnection/videofieldmode.md) — A setting that tells the connection how to interlace video flowing through it.
