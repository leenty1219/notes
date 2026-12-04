---
title: "distortionShader(_:maxSampleOffset:)"
path: /documentation/swiftui/graphicscontext/filter/distortionshader(_:maxsampleoffset:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/distortionshader(_:maxsampleoffset:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# distortionShader(_:maxSampleOffset:)

*Type Method*

Returns a filter that applies `shader` as a geometric distortion effect on the location of each pixel.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static func distortionShader(_ shader: Shader, maxSampleOffset: CGSize) -> GraphicsContext.Filter
```

## Parameters

- `shader`: The shader to apply as a distortion effect.
- `maxSampleOffset`: The maximum distance in each axis between the returned source pixel position and the destination pixel position, for all source pixels.

## Return Value

A new filter that applies the shader as a distortion effect.

## Discussion

For a shader function to act as a distortion effect it must have a function signature matching:

```swift
[[ stitchable ]] float2 name(float2 position, args...)
```

where `position` is the user-space coordinates of the destination pixel applied to the shader. `args...` should be compatible with the uniform arguments bound to `shader`. The function should return the user-space coordinates of the corresponding source pixel.

## See Also

### Using a custom Metal shader

- [`colorShader(_:)`](colorshader(__)~3d13bf.md) — Returns a filter that applies `shader` to the color of each source pixel.
- [`layerShader(_:maxSampleOffset:)`](layershader(__maxsampleoffset_)~b80597.md) — Returns a filter that applies `shader` to the contents of the source layer.
