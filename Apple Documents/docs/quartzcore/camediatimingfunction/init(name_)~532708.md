---
title: "init(name:)"
path: /documentation/quartzcore/camediatimingfunction/init(name:)
url: https://developer.apple.com/documentation/quartzcore/camediatimingfunction/init(name:)
kind: init
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# init(name:)

*Initializer*

Creates and returns a new instance of `CAMediaTimingFunction` configured with the predefined timing function specified by `name`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
convenience init(name: CAMediaTimingFunctionName)
```

## Parameters

- `name`: The timing function to use as specified in [Predefined Timing Functions](../predefined-timing-functions.md).

## Return Value

A new instance of `CAMediaTimingFunction` with the timing function specified by `name`.

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)

### Creating Timing Functions

- [`init(controlPoints:_:_:_:)`](init(controlpoints_______)~816aa0.md) — Returns an initialized timing function modeled as a cubic Bézier curve using the specified control points.
