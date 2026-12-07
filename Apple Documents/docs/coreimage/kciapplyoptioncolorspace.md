---
title: "kCIApplyOptionColorSpace"
path: /documentation/coreimage/kciapplyoptioncolorspace
url: https://developer.apple.com/documentation/coreimage/kciapplyoptioncolorspace
kind: var
module: Core Image
platforms: "macOS 10.4+"
---

# kCIApplyOptionColorSpace

*Global Variable*

The color space of the produced image.

**Availability:** macOS 10.4+

```swift
let kCIApplyOptionColorSpace: String
```

## Discussion

The associated value must be an RGB [`CGColorSpace`](../coregraphics/cgcolorspace.md) object. If not specified, the output of the kernel is in the working color space of the Core Image context used to render the image.

## See Also

### Constants

- [`kCIApplyOptionExtent`](kciapplyoptionextent.md) — The extent of the image.
- [`kCIApplyOptionDefinition`](kciapplyoptiondefinition.md) — The domain of definition (DOD) of the produced image.
- [`kCIApplyOptionUserInfo`](kciapplyoptionuserinfo.md) — Information needed by a callback. The associated value is an object that Core Image will pass to any callbacks invoked for that filter.
