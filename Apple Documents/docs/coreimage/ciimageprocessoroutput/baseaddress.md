---
title: "baseAddress"
path: /documentation/coreimage/ciimageprocessoroutput/baseaddress
url: https://developer.apple.com/documentation/coreimage/ciimageprocessoroutput/baseaddress
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# baseAddress

*Instance Property*

The base address of CPU memory that your Core Image Processor Kernel can write pixels to.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var baseAddress: UnsafeMutableRawPointer { get }
```

## See Also

### Providing Output Image Data

- [`metalTexture`](metaltexture.md) — A Metal texture object that can be bound for output using Metal.
- [`pixelBuffer`](pixelbuffer.md) — An output pixelBuffer object that your Core Image Processor Kernel can write to.
- [`surface`](surface.md) — An output surface object that your Core Image Processor Kernel can write to.
