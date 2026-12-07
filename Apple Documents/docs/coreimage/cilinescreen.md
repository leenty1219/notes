---
title: "CILineScreen"
path: /documentation/coreimage/cilinescreen
url: https://developer.apple.com/documentation/coreimage/cilinescreen
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CILineScreen

*Protocol*

The properties you use to configure a line screen filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CILineScreen : CIFilterProtocol
```

## Topics

### Instance Properties

- [`angle`](cilinescreen/angle.md) — The angle of the pattern.
- [`center`](cilinescreen/center.md) — The x and y position to use as the center of the line screen pattern.
- [`inputImage`](cilinescreen/inputimage.md) — The image to use as an input image.
- [`sharpness`](cilinescreen/sharpness.md) — The sharpness of the pattern.
- [`width`](cilinescreen/width.md) — The distance between lines in the pattern.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`lineScreen()`](cifilter-swift.class/linescreen().md) — Creates a monochrome image with a series of small lines to add detail.

### Protocols

- [`CICircularScreen`](cicircularscreen.md) — The properties you use to configure a circular screen filter.
- [`CICMYKHalftone`](cicmykhalftone.md) — The properties you use to configure a CMYK halftone filter.
- [`CIDotScreen`](cidotscreen.md) — The properties you use to configure a dot screen filter.
- [`CIHatchedScreen`](cihatchedscreen.md) — The properties you use to configure a hatched screen filter.
