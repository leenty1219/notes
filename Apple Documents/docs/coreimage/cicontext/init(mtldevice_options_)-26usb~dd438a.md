---
title: "init(mtlDevice:options:)"
path: /documentation/coreimage/cicontext/init(mtldevice:options:)-26usb
url: https://developer.apple.com/documentation/coreimage/cicontext/init(mtldevice:options:)-26usb
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# init(mtlDevice:options:)

*Initializer*

Creates a Core Image context using the specified Metal device and options.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
init(mtlDevice device: any MTLDevice, options: [CIContextOption : Any]? = nil)
```

## Parameters

- `device`: The Metal device object to use for rendering.
- `options`: A dictionary that contains options for creating a [`CIContext`](../cicontext.md) object. You can pass any of the keys defined in [`CIContextOption`](../cicontextoption.md) along with the appropriate value.

## Return Value

A Core Image context.

## Discussion

Use this method to choose a specific Metal device for rendering when a system contains multiple Metal devices. To create a Metal-based context using the system’s default Metal device, use the [`contextWithOptions:`](contextwithoptions_~2bbdee.md) method.

## See Also

### Creating a Context for GPU-Based Rendering

- [`init(mtlDevice:)`](init(mtldevice_)-swey~0c4f96.md) — Creates a Core Image context using the specified Metal device.
- [`init(mtlCommandQueue:)`](init(mtlcommandqueue_)-7dtqk~7e6746.md)
- [`init(mtlCommandQueue:options:)`](init(mtlcommandqueue_options_)-6i3me~7ff77f.md)
