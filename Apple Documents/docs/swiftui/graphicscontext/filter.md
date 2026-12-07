---
title: "GraphicsContext.Filter"
path: /documentation/swiftui/graphicscontext/filter
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# GraphicsContext.Filter

*Structure*

A type that applies image processing operations to rendered content.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Filter
```

## Overview

Create and configure a filter that produces an image processing effect, like adding a drop shadow or a blur effect, by calling one of the factory methods defined by the `Filter` structure. Call the [`addFilter(_:options:)`](addfilter(__options_)~e58ecd.md) method to add the filter to a [`GraphicsContext`](../graphicscontext.md). The filter only affects content that you draw into the context after adding the filter.

## Topics

### Changing brightness and contrast

- [`brightness(_:)`](filter/brightness(__)~bc676d.md) — Returns a filter that applies a brightness adjustment.
- [`contrast(_:)`](filter/contrast(__)~8b2f7e.md) — Returns a filter that applies a contrast adjustment.

### Manipulating color

- [`saturation(_:)`](filter/saturation(__)~c8777d.md) — Returns a filter that applies a saturation adjustment.
- [`colorInvert(_:)`](filter/colorinvert(__)~75ccd4.md) — Returns a filter that inverts the color of their results.
- [`colorMultiply(_:)`](filter/colormultiply(__)~7ec0e8.md) — Returns a filter that multiplies each color component by the matching component of a given color.
- [`hueRotation(_:)`](filter/huerotation(__)~60caa0.md) — Returns a filter that applies a hue rotation adjustment.
- [`grayscale(_:)`](filter/grayscale(__)~90f8b3.md) — Returns a filter that applies a grayscale adjustment.
- [`colorMatrix(_:)`](filter/colormatrix(__)~b4a13a.md) — Returns a filter that multiplies by a given color matrix.

### Adding blur

- [`blur(radius:options:)`](filter/blur(radius_options_)~4f7057.md) — Returns a filter that applies a Gaussian blur.

### Adding a shadow

- [`shadow(color:radius:x:y:blendMode:options:)`](filter/shadow(color_radius_x_y_blendmode_options_)~09aa50.md) — Returns a filter that adds a shadow.

### Adjusting opacity

- [`luminanceToAlpha`](filter/luminancetoalpha.md) — Returns a filter that sets the opacity of each pixel based on its luminance.
- [`alphaThreshold(min:max:color:)`](filter/alphathreshold(min_max_color_)~c71248.md) — Returns a filter that replaces each pixel with alpha components within a range by a constant color, or transparency otherwise.

### Adding a transformation

- [`projectionTransform(_:)`](filter/projectiontransform(__)~b00af6.md) — Returns a filter that transforms the rasterized form of subsequent graphics primitives.

### Using a custom Metal shader

- [`colorShader(_:)`](filter/colorshader(__)~3d13bf.md) — Returns a filter that applies `shader` to the color of each source pixel.
- [`distortionShader(_:maxSampleOffset:)`](filter/distortionshader(__maxsampleoffset_)~05fa39.md) — Returns a filter that applies `shader` as a geometric distortion effect on the location of each pixel.
- [`layerShader(_:maxSampleOffset:)`](filter/layershader(__maxsampleoffset_)~b80597.md) — Returns a filter that applies `shader` to the contents of the source layer.

### Type Methods

- [`alphaMultiply(_:)`](filter/alphamultiply(__)~3bf8d5.md) — Returns a filter that multiplies the alpha component by a given color.
- [`colorMatrix(_:isPremultiplied:)`](filter/colormatrix(__ispremultiplied_)~6b2120.md) — Returns a filter that multiplies by a given color matrix.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Filtering

- [`addFilter(_:options:)`](addfilter(__options_)~e58ecd.md) — Adds a filter that applies to subsequent drawing operations.
- [`GraphicsContext.FilterOptions`](filteroptions.md) — Options that configure a filter that you add to a graphics context.
- [`GraphicsContext.BlurOptions`](bluroptions.md) — Options that configure the graphics context filter that creates blur.
- [`GraphicsContext.ShadowOptions`](shadowoptions.md) — Options that configure the graphics context filter that creates shadows.
