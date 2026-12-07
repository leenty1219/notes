---
title: "contextWithCGLContext:pixelFormat:options:"
path: /documentation/coreimage/cicontext/contextwithcglcontext:pixelformat:options:
url: https://developer.apple.com/documentation/coreimage/cicontext/contextwithcglcontext:pixelformat:options:
kind: method
module: Core Image
platforms: "macOS 10.4+ (deprecated 10.6)"
---

# contextWithCGLContext:pixelFormat:options:

*Type Method*

Creates a Core Image context from a CGL context, using the specified options and pixel format object.

**Availability:** macOS 10.4+ (deprecated 10.6)

```occ
+ (CIContext *) contextWithCGLContext:(CGLContextObj) cglctx pixelFormat:(CGLPixelFormatObj) pixelFormat options:(NSDictionary<NSString *,id> *) options;
```

## Parameters

- `cglctx`: A CGL context (`CGLContextObj` object) obtain by calling the CGL function `CGLCreateContext`.
- `pixelFormat`: A CGL pixel format object (`CGLPixelFormatObj` object) created by calling the CGL function `CGLChoosePixelFormat`. This argument must be the same pixel format object used to create the CGL context. The pixel format object must be valid for the lifetime of the Core Image context. Don’t release the pixel format object until after you release the Core Image context.
- `options`: A dictionary that contains color space information. You can provide the keys [`outputColorSpace`](../cicontextoption/outputcolorspace.md) or [`workingColorSpace`](../cicontextoption/workingcolorspace.md) along with a [`CGColorSpace`](../../coregraphics/cgcolorspace.md) object for each color space.

## See Also

### Related Documentation

- [`init(cgContext:options:)`](init(cgcontext_options_)-6p78w~ef66b8.md) — Creates a Core Image context from a Quartz context, using the specified options.

### Deprecated

- [`init(cglContext:pixelFormat:colorSpace:options:)`](init(cglcontext_pixelformat_colorspace_options_)-6rp6d~b97ac6.md) — Creates a Core Image context from a CGL context, using the specified options, color space, and pixel format object. *(deprecated)*
- [`init(eaglContext:)`](init(eaglcontext_)-8ajef~af0875.md) — Creates a Core Image context from an EAGL context. *(deprecated)*
- [`init(eaglContext:options:)`](init(eaglcontext_options_)-6uyqj~a8d920.md) — Creates a Core Image context from an EAGL context using the specified options. *(deprecated)*
- [`createCGLayer(with:info:)`](createcglayer(with_info_)~06d8b1.md) — Creates a CGLayer object from the provided parameters. *(deprecated)*
- [`draw(_:at:from:)`](draw(__at_from_)~e5d15d.md) — Renders a region of an image to a point in the context destination. *(deprecated)*
