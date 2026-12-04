---
title: "CIDotScreen"
path: /documentation/coreimage/cidotscreen
url: https://developer.apple.com/documentation/coreimage/cidotscreen
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIDotScreen

*Protocol*

The properties you use to configure a dot screen filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIDotScreen : CIFilterProtocol
```

## Topics

### Instance Properties

- [`angle`](cidotscreen/angle.md) — The angle of the pattern.
- [`center`](cidotscreen/center.md) — The x and y position to use as the center of the dot screen pattern.
- [`inputImage`](cidotscreen/inputimage.md) — The image to use as an input image.
- [`sharpness`](cidotscreen/sharpness.md) — The sharpness of the pattern.
- [`width`](cidotscreen/width.md) — The distance between dots in the pattern.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`dotScreen()`](cifilter-swift.class/dotscreen().md) — Creates a monochrome image with a series of dots to add detail.

### Protocols

- [`CICircularScreen`](cicircularscreen.md) — The properties you use to configure a circular screen filter.
- [`CICMYKHalftone`](cicmykhalftone.md) — The properties you use to configure a CMYK halftone filter.
- [`CIHatchedScreen`](cihatchedscreen.md) — The properties you use to configure a hatched screen filter.
- [`CILineScreen`](cilinescreen.md) — The properties you use to configure a line screen filter.
