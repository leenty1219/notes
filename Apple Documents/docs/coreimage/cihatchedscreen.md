---
title: "CIHatchedScreen"
path: /documentation/coreimage/cihatchedscreen
url: https://developer.apple.com/documentation/coreimage/cihatchedscreen
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIHatchedScreen

*Protocol*

The properties you use to configure a hatched screen filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIHatchedScreen : CIFilterProtocol
```

## Topics

### Instance Properties

- [`angle`](cihatchedscreen/angle.md) — The angle of the pattern.
- [`center`](cihatchedscreen/center.md) — The x and y position to use as the center of the hatched screen pattern.
- [`inputImage`](cihatchedscreen/inputimage.md) — The image to use as an input image.
- [`sharpness`](cihatchedscreen/sharpness.md) — The amount of sharpening to apply.
- [`width`](cihatchedscreen/width.md) — The distance between lines in the pattern.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`hatchedScreen()`](cifilter-swift.class/hatchedscreen().md) — Creates a monochrome image with a series of lines to add detail.

### Protocols

- [`CICircularScreen`](cicircularscreen.md) — The properties you use to configure a circular screen filter.
- [`CICMYKHalftone`](cicmykhalftone.md) — The properties you use to configure a CMYK halftone filter.
- [`CIDotScreen`](cidotscreen.md) — The properties you use to configure a dot screen filter.
- [`CILineScreen`](cilinescreen.md) — The properties you use to configure a line screen filter.
