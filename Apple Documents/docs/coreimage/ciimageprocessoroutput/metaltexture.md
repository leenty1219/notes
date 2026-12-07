---
title: "metalTexture"
path: /documentation/coreimage/ciimageprocessoroutput/metaltexture
url: https://developer.apple.com/documentation/coreimage/ciimageprocessoroutput/metaltexture
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# metalTexture

*Instance Property*

A Metal texture object that can be bound for output using Metal.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var metalTexture: (any MTLTexture)? { get }
```

## See Also

### Providing Output Image Data

- [`baseAddress`](baseaddress.md) — The base address of CPU memory that your Core Image Processor Kernel can write pixels to.
- [`pixelBuffer`](pixelbuffer.md) — An output pixelBuffer object that your Core Image Processor Kernel can write to.
- [`surface`](surface.md) — An output surface object that your Core Image Processor Kernel can write to.
