---
title: "init(eaglContext:)"
path: /documentation/coreimage/cicontext/init(eaglcontext:)-8ajef
url: https://developer.apple.com/documentation/coreimage/cicontext/init(eaglcontext:)-8ajef
kind: init
module: Core Image
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS (deprecated 12.0)"
---

# init(eaglContext:)

*Initializer*

Creates a Core Image context from an EAGL context.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS (deprecated 12.0)

```swift
init(eaglContext: EAGLContext)
```

## Parameters

- `eaglContext`: The EAGL context to render to.

## Return Value

A Core Image context that targets OpenGL ES.

## Discussion

The OpenGL ES context must support OpenGL ES 2.0. All drawing performed using the methods listed in Drawing Images is rendered directly into the context.

## See Also

### Deprecated

- [`init(cglContext:pixelFormat:colorSpace:options:)`](init(cglcontext_pixelformat_colorspace_options_)-6rp6d~b97ac6.md) — Creates a Core Image context from a CGL context, using the specified options, color space, and pixel format object. *(deprecated)*
- [`init(eaglContext:options:)`](init(eaglcontext_options_)-6uyqj~a8d920.md) — Creates a Core Image context from an EAGL context using the specified options. *(deprecated)*
- [`init(forOfflineGPUAtIndex:)`](init(forofflinegpuatindex_)~871020.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display. *(deprecated)*
- [`init(forOfflineGPUAtIndex:colorSpace:options:sharedContext:)`](init(forofflinegpuatindex_colorspace_options_sharedcontext_)~51bb2c.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display, with the specified options. *(deprecated)*
- [`createCGLayer(with:info:)`](createcglayer(with_info_)~06d8b1.md) — Creates a CGLayer object from the provided parameters. *(deprecated)*
- [`draw(_:at:from:)`](draw(__at_from_)~e5d15d.md) — Renders a region of an image to a point in the context destination. *(deprecated)*
