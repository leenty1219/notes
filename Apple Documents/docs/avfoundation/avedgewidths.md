---
title: "AVEdgeWidths"
path: /documentation/avfoundation/avedgewidths
url: https://developer.apple.com/documentation/avfoundation/avedgewidths
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVEdgeWidths

*Structure*

A structure that defines edge processing region widths.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVEdgeWidths
```

## Topics

### Edge widths

- [`left`](avedgewidths/left.md) — The left-edge width.
- [`top`](avedgewidths/top.md) — The top-edge width.
- [`right`](avedgewidths/right.md) — The right-edge width.
- [`bottom`](avedgewidths/bottom.md) — The bottom-edge width.

### Initializers

- [`init()`](avedgewidths/init().md) — Creates an empty edge widths structure.
- [`init(left:top:right:bottom:)`](avedgewidths/init(left_top_right_bottom_)~eccccd.md) — Creates an edge widths structure with floating-point values.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting pixel and edge width information

- [`edgeWidths`](avvideocompositionrendercontext/edgewidths.md) — The width of the edge processing region on the left, top, right, and bottom edges, in pixels.
- [`pixelAspectRatio`](avvideocompositionrendercontext/pixelaspectratio.md) — The pixel aspect ratio for rendered frames.
- [`AVPixelAspectRatio`](avpixelaspectratio.md) — A structure that defines a pixel aspect ratio for a rendering context.
