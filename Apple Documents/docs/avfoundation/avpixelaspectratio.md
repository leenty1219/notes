---
title: "AVPixelAspectRatio"
path: /documentation/avfoundation/avpixelaspectratio
url: https://developer.apple.com/documentation/avfoundation/avpixelaspectratio
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPixelAspectRatio

*Structure*

A structure that defines a pixel aspect ratio for a rendering context.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVPixelAspectRatio
```

## Topics

### Spacing

- [`horizontalSpacing`](avpixelaspectratio/horizontalspacing.md) — The pixel aspect ratio’s horizontal spacing value.
- [`verticalSpacing`](avpixelaspectratio/verticalspacing.md) — The pixel aspect ratio’s vertical spacing value.

### Initializers

- [`init()`](avpixelaspectratio/init().md) — Creates an empty pixel aspect ratio.
- [`init(horizontalSpacing:verticalSpacing:)`](avpixelaspectratio/init(horizontalspacing_verticalspacing_)~b78c66.md) — Creates a pixel aspect ratio with horizontal and vertical spacing values.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting pixel and edge width information

- [`edgeWidths`](avvideocompositionrendercontext/edgewidths.md) — The width of the edge processing region on the left, top, right, and bottom edges, in pixels.
- [`AVEdgeWidths`](avedgewidths.md) — A structure that defines edge processing region widths.
- [`pixelAspectRatio`](avvideocompositionrendercontext/pixelaspectratio.md) — The pixel aspect ratio for rendered frames.
