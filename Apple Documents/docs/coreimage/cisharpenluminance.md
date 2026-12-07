---
title: "CISharpenLuminance"
path: /documentation/coreimage/cisharpenluminance
url: https://developer.apple.com/documentation/coreimage/cisharpenluminance
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CISharpenLuminance

*Protocol*

The properties you use to configure a sharpen luminance filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CISharpenLuminance : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](cisharpenluminance/inputimage.md) — The image to use as an input image.
- [`radius`](cisharpenluminance/radius.md) — The distance from the center of the effect.
- [`sharpness`](cisharpenluminance/sharpness.md) — The amount of sharpening to apply.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`sharpenLuminance()`](cifilter-swift.class/sharpenluminance().md) — Applies a sharpening effect to an image.

### Protocols

- [`CIUnsharpMask`](ciunsharpmask.md) — The properties you use to configure an unsharp mask filter.
