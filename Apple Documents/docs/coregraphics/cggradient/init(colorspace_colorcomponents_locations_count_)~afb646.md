---
title: "init(colorSpace:colorComponents:locations:count:)"
path: /documentation/coregraphics/cggradient/init(colorspace:colorcomponents:locations:count:)
url: https://developer.apple.com/documentation/coregraphics/cggradient/init(colorspace:colorcomponents:locations:count:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(colorSpace:colorComponents:locations:count:)

*Initializer*

Creates a CGGradient object from a color space and the provided color components and locations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(colorSpace space: CGColorSpace, colorComponents components: UnsafePointer<CGFloat>, locations: UnsafePointer<CGFloat>?, count: Int)
```

## Parameters

- `space`: The color space to use for the gradient. You cannot use a pattern or indexed color space.
- `components`: The color components for each color that defines the gradient. The components should be in the color space specified by `space`. If you are unsure of the number of components, you can call the function [`numberOfComponents`](../cgcolorspace/numberofcomponents.md).

  The number of items in this array should be the product of `count` and the number of components in the color space. For example, if the color space is an RGBA color space and you want to use two colors in the gradient (one for a starting location and another for an ending location), then you need to provide 8 values in `components`—red, green, blue, and alpha values for the first color, followed by red, green, blue, and alpha values for the second color.
- `locations`: The location for each color provided in `components`. Each location must be a `CGFloat` value in the range of 0 to 1, inclusive. If 0 and 1 are not in the `locations` array, Quartz uses the colors provided that are closest to 0 and 1 for those locations.

  If `locations`  is `NULL`, the first color in `colors`  is assigned to location `0`, the last color in`colors`  is assigned to location `1`, and intervening colors are assigned locations that are at equal intervals in between.
- `count`: The number of locations provided in the `locations` parameters.

## Return Value

A CGGradient object.

## See Also

### Related Documentation

- [`drawRadialGradient(_:startCenter:startRadius:endCenter:endRadius:options:)`](../cgcontext/drawradialgradient(__startcenter_startradius_endcenter_endradius_options_)~23c853.md) — Paints a gradient fill that varies along the area defined by the provided starting and ending circles.
- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
- [`drawLinearGradient(_:start:end:options:)`](../cgcontext/drawlineargradient(__start_end_options_)~f88ccc.md) — Paints a gradient fill that varies along the line defined by the provided starting and ending points.

### Creating Gradient Instances

- [`init(colorsSpace:colors:locations:)`](init(colorsspace_colors_locations_)~541a39.md) — Creates a gradient object from a color space and the provided color objects and locations.
