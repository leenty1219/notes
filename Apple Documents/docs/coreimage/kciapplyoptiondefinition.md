---
title: "kCIApplyOptionDefinition"
path: /documentation/coreimage/kciapplyoptiondefinition
url: https://developer.apple.com/documentation/coreimage/kciapplyoptiondefinition
kind: var
module: Core Image
platforms: "macOS 10.4+"
---

# kCIApplyOptionDefinition

*Global Variable*

The domain of definition (DOD) of the produced image.

**Availability:** macOS 10.4+

```swift
let kCIApplyOptionDefinition: String
```

## Discussion

The associated value is either a Core Image filter shape or a four-element array ([`NSArray`](../foundation/nsarray.md)) that specifies a rectangle.

## See Also

### Constants

- [`kCIApplyOptionExtent`](kciapplyoptionextent.md) — The extent of the image.
- [`kCIApplyOptionUserInfo`](kciapplyoptionuserinfo.md) — Information needed by a callback. The associated value is an object that Core Image will pass to any callbacks invoked for that filter.
- [`kCIApplyOptionColorSpace`](kciapplyoptioncolorspace.md) — The color space of the produced image.
