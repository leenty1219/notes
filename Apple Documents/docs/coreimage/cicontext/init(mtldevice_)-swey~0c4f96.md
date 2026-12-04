---
title: "init(mtlDevice:)"
path: /documentation/coreimage/cicontext/init(mtldevice:)-swey
url: https://developer.apple.com/documentation/coreimage/cicontext/init(mtldevice:)-swey
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# init(mtlDevice:)

*Initializer*

Creates a Core Image context using the specified Metal device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
init(mtlDevice device: any MTLDevice)
```

## Parameters

- `device`: The Metal device object to use for rendering.

## Return Value

A Core Image context.

## Discussion

Use this method to choose a specific Metal device for rendering when a system contains multiple Metal devices. To create a Metal-based context using the system’s default Metal device, use the [`contextWithOptions:`](contextwithoptions_~2bbdee.md) method.

## See Also

### Creating a Context for GPU-Based Rendering

- [`init(mtlDevice:options:)`](init(mtldevice_options_)-26usb~dd438a.md) — Creates a Core Image context using the specified Metal device and options.
- [`init(mtlCommandQueue:)`](init(mtlcommandqueue_)-7dtqk~7e6746.md)
- [`init(mtlCommandQueue:options:)`](init(mtlcommandqueue_options_)-6i3me~7ff77f.md)
