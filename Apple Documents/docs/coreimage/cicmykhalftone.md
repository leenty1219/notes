---
title: "CICMYKHalftone"
path: /documentation/coreimage/cicmykhalftone
url: https://developer.apple.com/documentation/coreimage/cicmykhalftone
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CICMYKHalftone

*Protocol*

The properties you use to configure a CMYK halftone filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CICMYKHalftone : CIFilterProtocol
```

## Topics

### Instance Properties

- [`angle`](cicmykhalftone/angle.md) — The angle of the pattern.
- [`center`](cicmykhalftone/center.md) — The x and y position to use as the center of the halftone pattern.
- [`grayComponentReplacement`](cicmykhalftone/graycomponentreplacement.md) — The gray component replacement value.
- [`inputImage`](cicmykhalftone/inputimage.md) — The image to use as an input image.
- [`sharpness`](cicmykhalftone/sharpness.md) — The sharpness of the pattern.
- [`underColorRemoval`](cicmykhalftone/undercolorremoval.md) — The under color removal value.
- [`width`](cicmykhalftone/width.md) — The distance between dots in the pattern.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`cmykHalftone()`](cifilter-swift.class/cmykhalftone().md) — Adds a series of colorful dots to an image.

### Protocols

- [`CICircularScreen`](cicircularscreen.md) — The properties you use to configure a circular screen filter.
- [`CIDotScreen`](cidotscreen.md) — The properties you use to configure a dot screen filter.
- [`CIHatchedScreen`](cihatchedscreen.md) — The properties you use to configure a hatched screen filter.
- [`CILineScreen`](cilinescreen.md) — The properties you use to configure a line screen filter.
