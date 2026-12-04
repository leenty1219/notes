---
title: "init(forOfflineGPUAtIndex:)"
path: /documentation/coreimage/cicontext/init(forofflinegpuatindex:)
url: https://developer.apple.com/documentation/coreimage/cicontext/init(forofflinegpuatindex:)
kind: init
module: Core Image
platforms: "macOS 10.10+ (deprecated 10.14)"
---

# init(forOfflineGPUAtIndex:)

*Initializer*

Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display.

**Availability:** macOS 10.10+ (deprecated 10.14)

```swift
init?(forOfflineGPUAtIndex index: UInt32)
```

## Parameters

- `index`: The index of the offline GPU with which to create the context; a number between zero and the value returned by the [`offlineGPUCount()`](offlinegpucount().md) method.

## Return Value

A Core Image context.

## Discussion

GPU devices that are not currently being used to drive a display can be used for Core Image rendering. Use the [`offlineGPUCount()`](offlinegpucount().md) method to determine whether any such GPUs are available.

To create a Metal-based Core Image context using an offline GPU, use the [`MTLCopyAllDevices()`](../../metal/mtlcopyalldevices().md) function to list Metal devices, then choose a device without a display to pass to the [`init(mtlDevice:)`](init(mtldevice_)-swey~0c4f96.md) method.

## See Also

### Deprecated

- [`init(cglContext:pixelFormat:colorSpace:options:)`](init(cglcontext_pixelformat_colorspace_options_)-6rp6d~b97ac6.md) — Creates a Core Image context from a CGL context, using the specified options, color space, and pixel format object. *(deprecated)*
- [`init(eaglContext:)`](init(eaglcontext_)-8ajef~af0875.md) — Creates a Core Image context from an EAGL context. *(deprecated)*
- [`init(eaglContext:options:)`](init(eaglcontext_options_)-6uyqj~a8d920.md) — Creates a Core Image context from an EAGL context using the specified options. *(deprecated)*
- [`init(forOfflineGPUAtIndex:colorSpace:options:sharedContext:)`](init(forofflinegpuatindex_colorspace_options_sharedcontext_)~51bb2c.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display, with the specified options. *(deprecated)*
- [`createCGLayer(with:info:)`](createcglayer(with_info_)~06d8b1.md) — Creates a CGLayer object from the provided parameters. *(deprecated)*
- [`draw(_:at:from:)`](draw(__at_from_)~e5d15d.md) — Renders a region of an image to a point in the context destination. *(deprecated)*
