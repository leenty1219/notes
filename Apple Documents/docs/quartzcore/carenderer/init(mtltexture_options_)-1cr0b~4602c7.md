---
title: "init(mtlTexture:options:)"
path: /documentation/quartzcore/carenderer/init(mtltexture:options:)-1cr0b
url: https://developer.apple.com/documentation/quartzcore/carenderer/init(mtltexture:options:)-1cr0b
kind: init
module: Core Animation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(mtlTexture:options:)

*Initializer*

Creates a layer renderer from a Metal texture.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
init(mtlTexture tex: any MTLTexture, options dict: [AnyHashable : Any]? = nil)
```

## See Also

### Creating a Renderer

- [`init(cglContext:options:)`](init(cglcontext_options_)-1l3m2~99e83d.md) — Creates and returns a `CARenderer` instance with the render target specified by the Core OpenGL context. *(deprecated)*
