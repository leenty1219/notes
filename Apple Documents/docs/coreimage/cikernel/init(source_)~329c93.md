---
title: "init(source:)"
path: /documentation/coreimage/cikernel/init(source:)
url: https://developer.apple.com/documentation/coreimage/cikernel/init(source:)
kind: init
module: Core Image
platforms: "iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.14), tvOS (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)"
---

# init(source:)

*Initializer*

Creates a single kernel object.

**Availability:** iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.14), tvOS (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)

```swift
convenience init?(source string: String)
```

## Parameters

- `string`: A program in the Core Image Kernel Language that contains a single routine marked using the `kernel` keyword.

## Return Value

A new kernel object. The class of the returned object can be [`CIKernel`](../cikernel.md), [`CIColorKernel`](../cicolorkernel.md), or [`CIWarpKernel`](../ciwarpkernel.md) depending on the type of routine specified in the Core Image Kernel Language source code string.

## Discussion

The Core Image Kernel Language is a dialect of the OpenGL Shading Language. See [Core Image Kernel Language Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004397) and [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185) for more details.

## See Also

### Related Documentation

- [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185)
- [Core Image Kernel Language Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004397)

### Deprecated

- [`makeKernels(source:)`](makekernels(source_)~f62bc0.md) — Creates and returns and array of  `CIKernel` objects. *(deprecated)*
