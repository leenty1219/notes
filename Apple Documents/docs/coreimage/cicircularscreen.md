---
title: "CICircularScreen"
path: /documentation/coreimage/cicircularscreen
url: https://developer.apple.com/documentation/coreimage/cicircularscreen
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CICircularScreen

*Protocol*

The properties you use to configure a circular screen filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CICircularScreen : CIFilterProtocol
```

## Topics

### Instance Properties

- [`center`](cicircularscreen/center.md) — The x and y position to use as the center of the circular screen pattern.
- [`inputImage`](cicircularscreen/inputimage.md) — The image to use as an input image.
- [`sharpness`](cicircularscreen/sharpness.md) — The sharpness of the circles.
- [`width`](cicircularscreen/width.md) — The distance between each circle in the pattern.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`circularScreen()`](cifilter-swift.class/circularscreen().md) — Adds a circular overlay to an image.

### Protocols

- [`CICMYKHalftone`](cicmykhalftone.md) — The properties you use to configure a CMYK halftone filter.
- [`CIDotScreen`](cidotscreen.md) — The properties you use to configure a dot screen filter.
- [`CIHatchedScreen`](cihatchedscreen.md) — The properties you use to configure a hatched screen filter.
- [`CILineScreen`](cilinescreen.md) — The properties you use to configure a line screen filter.
