---
title: "init(cglContext:options:)"
path: /documentation/quartzcore/carenderer/init(cglcontext:options:)-1l3m2
url: https://developer.apple.com/documentation/quartzcore/carenderer/init(cglcontext:options:)-1l3m2
kind: init
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# init(cglContext:options:)

*Initializer*

Creates and returns a `CARenderer` instance with the render target specified by the Core OpenGL context.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
init(cglContext ctx: UnsafeMutableRawPointer, options dict: [AnyHashable : Any]? = nil)
```

## Parameters

- `ctx`: A Core OpenGL render context that is used as the render target.
- `dict`: A dictionary of optional parameters.

## Return Value

A new instance of `CARenderer` that will use `ctx` as the render target.

## See Also

### Creating a Renderer

- [`init(mtlTexture:options:)`](init(mtltexture_options_)-1cr0b~4602c7.md) — Creates a layer renderer from a Metal texture.
