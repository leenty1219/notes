---
title: "objc_copyImageHeaders(_:)"
path: /documentation/objectivec/objc_copyimageheaders(_:)
url: https://developer.apple.com/documentation/objectivec/objc_copyimageheaders(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# objc_copyImageHeaders(_:)

*Function*

Returns the Mach headers of all the images loaded into the current process that contain Objective-C or Swift code.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func objc_copyImageHeaders(_ outCount: UnsafeMutablePointer<UInt32>?) -> UnsafeMutablePointer<OpaquePointer>
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
func objc_copyImageHeaders(_ outCount: UnsafeMutablePointer<UInt32>?) -> UnsafeMutablePointer<UnsafePointer<mach_header>>
```
*Platforms: Mac Catalyst, macOS*

## Parameters

- `outCount`: The number of image headers returned.

## Return Value

An array of @c mach_header pointers. The array contains @c *outCount pointers followed by a @c NULL terminator. You must free the array with
