---
title: "inputImage"
path: /documentation/coreimage/cisigneddistancegradientfromredmask/inputimage
url: https://developer.apple.com/documentation/coreimage/cisigneddistancegradientfromredmask/inputimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# inputImage

*Instance Property*

The input image whose red channel defines a mask. If the red channel pixel value is greater than 0.5 then the point is considered in the mask and output pixel will be a value between zero and negative one. Otherwise the output pixel will be a value between zero and one.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var inputImage: CIImage? { get set }
```
