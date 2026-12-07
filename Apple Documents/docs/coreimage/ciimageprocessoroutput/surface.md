---
title: "surface"
path: /documentation/coreimage/ciimageprocessoroutput/surface
url: https://developer.apple.com/documentation/coreimage/ciimageprocessoroutput/surface
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# surface

*Instance Property*

An output surface object that your Core Image Processor Kernel can write to.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var surface: IOSurfaceRef { get }
```

## See Also

### Providing Output Image Data

- [`baseAddress`](baseaddress.md) — The base address of CPU memory that your Core Image Processor Kernel can write pixels to.
- [`metalTexture`](metaltexture.md) — A Metal texture object that can be bound for output using Metal.
- [`pixelBuffer`](pixelbuffer.md) — An output pixelBuffer object that your Core Image Processor Kernel can write to.
