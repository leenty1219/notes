---
title: "CIUnsharpMask"
path: /documentation/coreimage/ciunsharpmask
url: https://developer.apple.com/documentation/coreimage/ciunsharpmask
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIUnsharpMask

*Protocol*

The properties you use to configure an unsharp mask filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIUnsharpMask : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](ciunsharpmask/inputimage.md) — The image to use as an input image.
- [`intensity`](ciunsharpmask/intensity.md) — The intensity of the effect.
- [`radius`](ciunsharpmask/radius.md) — The radius of the unsharp mask effect.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`unsharpMask()`](cifilter-swift.class/unsharpmask().md) — Increases an image’s contrast between two colors.

### Protocols

- [`CISharpenLuminance`](cisharpenluminance.md) — The properties you use to configure a sharpen luminance filter.
