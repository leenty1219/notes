---
title: "metalTexture"
path: /documentation/coreimage/ciimageprocessorinput/metaltexture
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorinput/metaltexture
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# metalTexture

*Instance Property*

A MTLTexture object that can be bound for input using Metal.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var metalTexture: (any MTLTexture)? { get }
```

## Discussion

> **Warning**
>
> This texture must not be modified by the [`CIImageProcessorKernel`](../ciimageprocessorkernel.md).

## See Also

### Accessing Input Image Data

- [`baseAddress`](baseaddress.md) — The base address of CPU memory that your Core Image Processor Kernel can read pixels from.
- [`pixelBuffer`](pixelbuffer.md) — An input pixel buffer object that your Core Image Processor Kernel can read from.
- [`surface`](surface.md) — An input surface object that your Core Image Processor Kernel can read from.
