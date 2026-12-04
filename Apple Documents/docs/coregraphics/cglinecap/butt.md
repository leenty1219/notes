---
title: "CGLineCap.butt"
path: /documentation/coregraphics/cglinecap/butt
url: https://developer.apple.com/documentation/coregraphics/cglinecap/butt
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGLineCap.butt

*Case*

A line with a squared-off end. Core Graphics draws the line to extend only to the exact endpoint of the path. This is the default.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case butt
```

## See Also

### Constants

- [`CGLineCap.round`](round.md) — A line with a rounded end. Core Graphics draws the line to extend beyond the endpoint of the path. The line ends with a semicircular arc with a radius of 1/2 the line’s width, centered on the endpoint.
- [`CGLineCap.square`](square.md) — A line with a squared-off end. Core Graphics extends the line beyond the endpoint of the path for a distance equal to half the line width.
