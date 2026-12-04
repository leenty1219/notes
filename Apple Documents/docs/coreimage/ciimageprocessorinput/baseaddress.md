---
title: "baseAddress"
path: /documentation/coreimage/ciimageprocessorinput/baseaddress
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorinput/baseaddress
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# baseAddress

*Instance Property*

The base address of CPU memory that your Core Image Processor Kernel can read pixels from.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var baseAddress: UnsafeRawPointer { get }
```

## Discussion

> **Warning**
>
> This memory must not be modified by the [`CIImageProcessorKernel`](../ciimageprocessorkernel.md).

## See Also

### Accessing Input Image Data

- [`metalTexture`](metaltexture.md) — A MTLTexture object that can be bound for input using Metal.
- [`pixelBuffer`](pixelbuffer.md) — An input pixel buffer object that your Core Image Processor Kernel can read from.
- [`surface`](surface.md) — An input surface object that your Core Image Processor Kernel can read from.
