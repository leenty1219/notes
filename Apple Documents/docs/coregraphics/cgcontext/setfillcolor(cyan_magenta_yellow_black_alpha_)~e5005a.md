---
title: "setFillColor(cyan:magenta:yellow:black:alpha:)"
path: /documentation/coregraphics/cgcontext/setfillcolor(cyan:magenta:yellow:black:alpha:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setfillcolor(cyan:magenta:yellow:black:alpha:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setFillColor(cyan:magenta:yellow:black:alpha:)

*Instance Method*

Sets the current fill color to a value in the DeviceCMYK color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setFillColor(cyan: CGFloat, magenta: CGFloat, yellow: CGFloat, black: CGFloat, alpha: CGFloat)
```

## Parameters

- `cyan`: The cyan intensity value for the color to set. The DeviceCMYK color space permits the specification of a value ranging from 0.0 (does not absorb the secondary color) to 1.0 (fully absorbs the secondary color).
- `magenta`: The magenta intensity value for the color to set. The DeviceCMYK color space permits the specification of a value ranging from 0.0 (does not absorb the secondary color) to 1.0 (fully absorbs the secondary color).
- `yellow`: The yellow intensity value for the color to set. The DeviceCMYK color space permits the specification of a value ranging from 0.0 (does not absorb the secondary color) to 1.0 (fully absorbs the secondary color).
- `black`: The black intensity value for the color to set. The DeviceCMYK color space permits the specification of a value ranging from 0.0 (does not absorb the secondary color) to 1.0 (fully absorbs the secondary color).
- `alpha`: A value that specifies the opacity level. Values can range from `0.0` (transparent) to `1.0` (opaque). Values outside this range are clipped to `0.0` or `1.0`.

## Discussion

Core Graphics provides convenience functions for each of the device color spaces that allow you to set the fill or stroke color space and the fill or stroke color with one function call.

When you call this function, two things happen:

- Core Graphics sets the current fill color space to DeviceCMYK.
- Core Graphics sets the current fill color to the value specified by the `cyan`, `magenta`, `yellow`, `black`, and `alpha` parameters.

## See Also

### Setting Fill, Stroke, and Shadow Colors

- [`setFillColor(_:)`](setfillcolor(__)-8lhn8~a9ea39.md) — Sets the current fill color in a graphics context, using a CGColor.
- [`setFillColor(_:)`](setfillcolor(__)-756dy~8ee393.md) — Sets the current fill color.
- [`setFillColor(gray:alpha:)`](setfillcolor(gray_alpha_)~61a553.md) — Sets the current fill color to a value in the DeviceGray color space.
- [`setFillColor(red:green:blue:alpha:)`](setfillcolor(red_green_blue_alpha_)~e28709.md) — Sets the current fill color to a value in the DeviceRGB color space.
- [`setFillColorSpace(_:)`](setfillcolorspace(__)~634a4b.md) — Sets the fill color space in a graphics context.
- [`setShadow(offset:blur:)`](setshadow(offset_blur_)~9da2c8.md) — Enables shadowing in a graphics context.
- [`setShadow(offset:blur:color:)`](setshadow(offset_blur_color_)~643fe7.md) — Enables shadowing with color a graphics context.
- [`setStrokeColor(_:)`](setstrokecolor(__)-1sskg~c92b53.md) — Sets the current stroke color in a context, using a CGColor.
- [`setStrokeColor(_:)`](setstrokecolor(__)-4pd8p~ac6646.md) — Sets the current stroke color.
- [`setStrokeColor(cyan:magenta:yellow:black:alpha:)`](setstrokecolor(cyan_magenta_yellow_black_alpha_)~f3c3b4.md) — Sets the current stroke color to a value in the DeviceCMYK color space.
- [`setStrokeColor(gray:alpha:)`](setstrokecolor(gray_alpha_)~3f3e2f.md) — Sets the current stroke color to a value in the DeviceGray color space.
- [`setStrokeColor(red:green:blue:alpha:)`](setstrokecolor(red_green_blue_alpha_)~638887.md) — Sets the current stroke color to a value in the DeviceRGB color space.
- [`setStrokeColorSpace(_:)`](setstrokecolorspace(__)~bf5fc4.md) — Sets the stroke color space in a graphics context.
- [`setStrokePattern(_:colorComponents:)`](setstrokepattern(__colorcomponents_)~fbacc8.md) — Sets the stroke pattern in the specified graphics context.
- [`setAlpha(_:)`](setalpha(__)~74b9d8.md) — Sets the opacity level for objects drawn in a graphics context.
