---
title: "createCGLayer(with:info:)"
path: /documentation/coreimage/cicontext/createcglayer(with:info:)
url: https://developer.apple.com/documentation/coreimage/cicontext/createcglayer(with:info:)
kind: method
module: Core Image
platforms: "macOS 10.4+ (deprecated 10.11)"
---

# createCGLayer(with:info:)

*Instance Method*

Creates a CGLayer object from the provided parameters.

**Availability:** macOS 10.4+ (deprecated 10.11)

```swift
func createCGLayer(with size: CGSize, info: CFDictionary?) -> CGLayer?
```

## Parameters

- `size`: The size, in default user space units, of the layer relative to the graphics context.
- `info`: A dictionary, which is passed to `CGLayerCreateWithContext` as the `auxiliaryInfo` parameter. Pass `NULL` because this parameter is reserved for future use.

## Return Value

A CGLayer object.

## Discussion

After calling this method, Core Image draws content into the CGLayer object. Core Image creates a CGLayer object by calling the Quartz 2D function [`init(_:size:auxiliaryInfo:)`](../../coregraphics/cglayer/init(__size_auxiliaryinfo_)~1fac5b.md), whose prototype is:

```objc
CGLayerRef CGLayerCreateWithContext (
   CGContextRef context,
   CGSize size,
   CFDictionaryRef auxiliaryInfo
);
```

Core Image passes the [`CIContext`](../cicontext.md) object as the `context` parameter, the size as the `size` parameter, and the dictionary as the `auxiliaryInfo` parameter. For more information on CGLayer objects, see [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066) and [`CGLayer`](../../coregraphics/cglayer.md).

## See Also

### Deprecated

- [`init(cglContext:pixelFormat:colorSpace:options:)`](init(cglcontext_pixelformat_colorspace_options_)-6rp6d~b97ac6.md) — Creates a Core Image context from a CGL context, using the specified options, color space, and pixel format object. *(deprecated)*
- [`init(eaglContext:)`](init(eaglcontext_)-8ajef~af0875.md) — Creates a Core Image context from an EAGL context. *(deprecated)*
- [`init(eaglContext:options:)`](init(eaglcontext_options_)-6uyqj~a8d920.md) — Creates a Core Image context from an EAGL context using the specified options. *(deprecated)*
- [`init(forOfflineGPUAtIndex:)`](init(forofflinegpuatindex_)~871020.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display. *(deprecated)*
- [`init(forOfflineGPUAtIndex:colorSpace:options:sharedContext:)`](init(forofflinegpuatindex_colorspace_options_sharedcontext_)~51bb2c.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display, with the specified options. *(deprecated)*
- [`draw(_:at:from:)`](draw(__at_from_)~e5d15d.md) — Renders a region of an image to a point in the context destination. *(deprecated)*
