---
title: "draw(_:at:from:)"
path: /documentation/coreimage/cicontext/draw(_:at:from:)
url: https://developer.apple.com/documentation/coreimage/cicontext/draw(_:at:from:)
kind: method
module: Core Image
platforms: "iOS 5.0+ (deprecated 6.0), iPadOS 5.0+ (deprecated 6.0), Mac Catalyst 5.0+ (deprecated 6.0), tvOS, visionOS 1.0+ (deprecated 1.0)"
---

# draw(_:at:from:)

*Instance Method*

Renders a region of an image to a point in the context destination.

**Availability:** iOS 5.0+ (deprecated 6.0), iPadOS 5.0+ (deprecated 6.0), Mac Catalyst 5.0+ (deprecated 6.0), tvOS, visionOS 1.0+ (deprecated 1.0)

```swift
func draw(_ image: CIImage, at atPoint: CGPoint, from fromRect: CGRect)
```

## Parameters

- `image`: A Core Image image object.
- `atPoint`: The point in the context destination to draw to.
- `fromRect`: The region of the image to draw.

## Discussion

This method because it is ambiguous as to the units of the dimensions and won’t work as expected in a high-resolution environment which is why you should use `drawImage:inRect:fromRect:` instead.

On iOS platforms, this method draws the image onto a render buffer for the OpenGL ES context. Use this method only if the [`CIContext`](../cicontext.md) object is created with `contextWithEAGLContext:`, and hence, you are rendering to a CAEAGLLayer.

## See Also

### Deprecated

- [`init(cglContext:pixelFormat:colorSpace:options:)`](init(cglcontext_pixelformat_colorspace_options_)-6rp6d~b97ac6.md) — Creates a Core Image context from a CGL context, using the specified options, color space, and pixel format object. *(deprecated)*
- [`init(eaglContext:)`](init(eaglcontext_)-8ajef~af0875.md) — Creates a Core Image context from an EAGL context. *(deprecated)*
- [`init(eaglContext:options:)`](init(eaglcontext_options_)-6uyqj~a8d920.md) — Creates a Core Image context from an EAGL context using the specified options. *(deprecated)*
- [`init(forOfflineGPUAtIndex:)`](init(forofflinegpuatindex_)~871020.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display. *(deprecated)*
- [`init(forOfflineGPUAtIndex:colorSpace:options:sharedContext:)`](init(forofflinegpuatindex_colorspace_options_sharedcontext_)~51bb2c.md) — Creates an OpenGL-based Core Image context using a GPU that is not currently driving a display, with the specified options. *(deprecated)*
- [`createCGLayer(with:info:)`](createcglayer(with_info_)~06d8b1.md) — Creates a CGLayer object from the provided parameters. *(deprecated)*
