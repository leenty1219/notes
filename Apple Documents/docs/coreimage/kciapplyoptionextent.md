---
title: "kCIApplyOptionExtent"
path: /documentation/coreimage/kciapplyoptionextent
url: https://developer.apple.com/documentation/coreimage/kciapplyoptionextent
kind: var
module: Core Image
platforms: "macOS 10.4+"
---

# kCIApplyOptionExtent

*Global Variable*

The extent of the image.

**Availability:** macOS 10.4+

```swift
let kCIApplyOptionExtent: String
```

## Discussion

The size of the produced image. The associated value is a four-element array ([`NSArray`](../foundation/nsarray.md)) that specifies the x-value of the rectangle origin, the y-value of the rectangle origin, and the width and height.

## See Also

### Constants

- [`kCIApplyOptionDefinition`](kciapplyoptiondefinition.md) — The domain of definition (DOD) of the produced image.
- [`kCIApplyOptionUserInfo`](kciapplyoptionuserinfo.md) — Information needed by a callback. The associated value is an object that Core Image will pass to any callbacks invoked for that filter.
- [`kCIApplyOptionColorSpace`](kciapplyoptioncolorspace.md) — The color space of the produced image.
