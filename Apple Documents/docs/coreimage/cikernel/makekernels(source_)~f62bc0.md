---
title: "makeKernels(source:)"
path: /documentation/coreimage/cikernel/makekernels(source:)
url: https://developer.apple.com/documentation/coreimage/cikernel/makekernels(source:)
kind: method
module: Core Image
platforms: "iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.14), tvOS (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)"
---

# makeKernels(source:)

*Type Method*

Creates and returns and array of  `CIKernel` objects.

**Availability:** iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.14), tvOS (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)

```swift
class func makeKernels(source string: String) -> [CIKernel]?
```

## Parameters

- `string`: A program in the Core Image Kernel Language that contains one or more routines, each of which is marked using the `kernel` keyword.

## Return Value

An array of  `CIKernel` objects. The array contains one `CIKernel` objects for each kernel routine in the supplied string. Each object in the array can be of class [`CIKernel`](../cikernel.md), [`CIColorKernel`](../cicolorkernel.md), or [`CIWarpKernel`](../ciwarpkernel.md) depending on the corresponding routine specified in the Core Image Kernel Language source code string.

## Discussion

The Core Image Kernel Language is a dialect of the OpenGL Shading Language. See [Core Image Kernel Language Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004397) and [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185) for more details.

## See Also

### Deprecated

- [`init(source:)`](init(source_)~329c93.md) — Creates a single kernel object. *(deprecated)*
