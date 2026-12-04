---
title: "CGLineJoin.bevel"
path: /documentation/coregraphics/cglinejoin/bevel
url: https://developer.apple.com/documentation/coregraphics/cglinejoin/bevel
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGLineJoin.bevel

*Case*

A join with a squared-off end. Core Graphics draws the line to extend beyond the endpoint of the path, for a distance of 1/2 the line’s width.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case bevel
```

## See Also

### Constants

- [`CGLineJoin.miter`](miter.md)
- [`CGLineJoin.round`](round.md) — A join with a rounded end. Core Graphics draws the line to extend beyond the endpoint of the path. The line ends with a semicircular arc with a radius of 1/2 the line’s width, centered on the endpoint.
