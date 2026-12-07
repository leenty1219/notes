---
title: "init(source:)"
path: /documentation/coreimage/ciblendkernel/init(source:)
url: https://developer.apple.com/documentation/coreimage/ciblendkernel/init(source:)
kind: init
module: Core Image
platforms: "iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.14), tvOS 11.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)"
---

# init(source:)

*Initializer*

Creates a custom blend kernel from a program string.

**Availability:** iOS 8.0+ (deprecated 12.0), iPadOS 8.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.14), tvOS 11.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)

```swift
convenience init?(source string: String)
```

## Parameters

- `string`: A program in the Core Image Kernel Language that contains a single routine marked using the `kernel` keyword.

## Return Value

A new blend kernel object, or nil if the specified source code does not contain a valid blend kernel routine.

## Discussion

This method is similar to the [`init(source:)`](../cikernel/init(source_)~329c93.md) method of the superclass [`CIKernel`](../cikernel.md), but creates only blend kernels. Use this method when you want to ensure that the type of kernel object returned (if any) is always [`CIBlendKernel`](../ciblendkernel.md).
