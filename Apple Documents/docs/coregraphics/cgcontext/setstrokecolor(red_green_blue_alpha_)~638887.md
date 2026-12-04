---
title: "setStrokeColor(red:green:blue:alpha:)"
path: /documentation/coregraphics/cgcontext/setstrokecolor(red:green:blue:alpha:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setstrokecolor(red:green:blue:alpha:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setStrokeColor(red:green:blue:alpha:)

*Instance Method*

Sets the current stroke color to a value in the DeviceRGB color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setStrokeColor(red: CGFloat, green: CGFloat, blue: CGFloat, alpha: CGFloat)
```

## Parameters

- `red`: The red intensity value for the color to set. The DeviceRGB color space permits the specification of a value ranging from `0.0` (zero intensity) to `1.0` (full intensity).
- `green`: The green intensity value for the color to set. The DeviceRGB color space permits the specification of a value ranging from `0.0` (zero intensity) to `1.0` (full intensity).
- `blue`: The blue intensity value for the color to set. The DeviceRGB color space permits the specification of a value ranging from `0.0` (zero intensity) to `1.0` (full intensity).
- `alpha`: A value that specifies the opacity level. Values can range from `0.0` (transparent) to `1.0` (opaque). Values outside this range are clipped to `0.0` or `1.0`.

## Discussion

When you call this function, two things happen:

- Core Graphics sets the current stroke color space to DeviceRGB.
- Core Graphics sets the current stroke color to the value specified by the `red`, `green`, `blue`, and `alpha` parameters.

## See Also

### Setting Fill, Stroke, and Shadow Colors

- [`setFillColor(_:)`](setfillcolor(__)-8lhn8~a9ea39.md) — Sets the current fill color in a graphics context, using a CGColor.
- [`setFillColor(_:)`](setfillcolor(__)-756dy~8ee393.md) — Sets the current fill color.
- [`setFillColor(cyan:magenta:yellow:black:alpha:)`](setfillcolor(cyan_magenta_yellow_black_alpha_)~e5005a.md) — Sets the current fill color to a value in the DeviceCMYK color space.
- [`setFillColor(gray:alpha:)`](setfillcolor(gray_alpha_)~61a553.md) — Sets the current fill color to a value in the DeviceGray color space.
- [`setFillColor(red:green:blue:alpha:)`](setfillcolor(red_green_blue_alpha_)~e28709.md) — Sets the current fill color to a value in the DeviceRGB color space.
- [`setFillColorSpace(_:)`](setfillcolorspace(__)~634a4b.md) — Sets the fill color space in a graphics context.
- [`setShadow(offset:blur:)`](setshadow(offset_blur_)~9da2c8.md) — Enables shadowing in a graphics context.
- [`setShadow(offset:blur:color:)`](setshadow(offset_blur_color_)~643fe7.md) — Enables shadowing with color a graphics context.
- [`setStrokeColor(_:)`](setstrokecolor(__)-1sskg~c92b53.md) — Sets the current stroke color in a context, using a CGColor.
- [`setStrokeColor(_:)`](setstrokecolor(__)-4pd8p~ac6646.md) — Sets the current stroke color.
- [`setStrokeColor(cyan:magenta:yellow:black:alpha:)`](setstrokecolor(cyan_magenta_yellow_black_alpha_)~f3c3b4.md) — Sets the current stroke color to a value in the DeviceCMYK color space.
- [`setStrokeColor(gray:alpha:)`](setstrokecolor(gray_alpha_)~3f3e2f.md) — Sets the current stroke color to a value in the DeviceGray color space.
- [`setStrokeColorSpace(_:)`](setstrokecolorspace(__)~bf5fc4.md) — Sets the stroke color space in a graphics context.
- [`setStrokePattern(_:colorComponents:)`](setstrokepattern(__colorcomponents_)~fbacc8.md) — Sets the stroke pattern in the specified graphics context.
- [`setAlpha(_:)`](setalpha(__)~74b9d8.md) — Sets the opacity level for objects drawn in a graphics context.
