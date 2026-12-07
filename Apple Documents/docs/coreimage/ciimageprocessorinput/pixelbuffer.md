---
title: "pixelBuffer"
path: /documentation/coreimage/ciimageprocessorinput/pixelbuffer
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorinput/pixelbuffer
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# pixelBuffer

*Instance Property*

An input pixel buffer object that your Core Image Processor Kernel can read from.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var pixelBuffer: CVPixelBuffer? { get }
```

## Discussion

> **Warning**
>
> This buffer must not be modified by the [`CIImageProcessorKernel`](../ciimageprocessorkernel.md).

## See Also

### Accessing Input Image Data

- [`baseAddress`](baseaddress.md) — The base address of CPU memory that your Core Image Processor Kernel can read pixels from.
- [`metalTexture`](metaltexture.md) — A MTLTexture object that can be bound for input using Metal.
- [`surface`](surface.md) — An input surface object that your Core Image Processor Kernel can read from.
