---
title: "init(source:)"
path: /documentation/coreimage/ciwarpkernel/init(source:)
url: https://developer.apple.com/documentation/coreimage/ciwarpkernel/init(source:)
kind: init
module: Core Image
platforms: "iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.14), tvOS (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)"
---

# init(source:)

*Initializer*

Creates a warp kernel object from the specified kernel source code.

**Availability:** iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.14), tvOS (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)

```swift
convenience init?(source string: String)
```

## Parameters

- `string`: A program in the Core Image Kernel Language that contains a single routine marked using the `kernel` keyword.

## Return Value

A new warp kernel object, or nil if the specified source code does not contain a valid warp kernel routine.

## Discussion

This method is similar to the [`init(source:)`](../cikernel/init(source_)~329c93.md) method of the superclass [`CIKernel`](../cikernel.md), but creates only warp kernels. Use this method when you want to ensure that the type of kernel object returned (if any) is always [`CIWarpKernel`](../ciwarpkernel.md).
