---
title: "AVCaptionPoint"
path: /documentation/avfoundation/avcaptionpoint
url: https://developer.apple.com/documentation/avfoundation/avcaptionpoint
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# AVCaptionPoint

*Structure*

A structure that defines the origin point for a caption.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```swift
struct AVCaptionPoint
```

## Topics

### Inspecting the point

- [`x`](avcaptionpoint/x.md) — The point’s x coordinate.
- [`y`](avcaptionpoint/y.md) — The point’s y coordinate.

### Initializers

- [`init()`](avcaptionpoint/init().md) — Creates a caption dimension.
- [`init(x:y:)`](avcaptionpoint/init(x_y_)~0b9e13.md) — Creates a caption point with x and y coordinates.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Accessing the location

- [`origin`](avcaptionregion/origin.md) — The region’s top-left position.
