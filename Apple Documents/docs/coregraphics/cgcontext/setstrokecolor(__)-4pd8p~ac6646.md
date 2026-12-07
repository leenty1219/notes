---
title: "setStrokeColor(_:)"
path: /documentation/coregraphics/cgcontext/setstrokecolor(_:)-4pd8p
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setstrokecolor(_:)-4pd8p
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setStrokeColor(_:)

*Instance Method*

Sets the current stroke color.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setStrokeColor(_ components: UnsafePointer<CGFloat>)
```

## Parameters

- `components`: An array of intensity values describing the color to set. The number of array elements must equal the number of components in the current stroke color space, plus an additional component for the alpha value.

## Discussion

The current stroke color space must not be a pattern color space. For information on setting the stroke color when using a pattern color space, see [`setStrokePattern(_:colorComponents:)`](setstrokepattern(__colorcomponents_)~fbacc8.md). Note that the preferred API is now [`setStrokeColor(_:)`](setstrokecolor(__)-1sskg~c92b53.md).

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
- [`setStrokeColor(cyan:magenta:yellow:black:alpha:)`](setstrokecolor(cyan_magenta_yellow_black_alpha_)~f3c3b4.md) — Sets the current stroke color to a value in the DeviceCMYK color space.
- [`setStrokeColor(gray:alpha:)`](setstrokecolor(gray_alpha_)~3f3e2f.md) — Sets the current stroke color to a value in the DeviceGray color space.
- [`setStrokeColor(red:green:blue:alpha:)`](setstrokecolor(red_green_blue_alpha_)~638887.md) — Sets the current stroke color to a value in the DeviceRGB color space.
- [`setStrokeColorSpace(_:)`](setstrokecolorspace(__)~bf5fc4.md) — Sets the stroke color space in a graphics context.
- [`setStrokePattern(_:colorComponents:)`](setstrokepattern(__colorcomponents_)~fbacc8.md) — Sets the stroke pattern in the specified graphics context.
- [`setAlpha(_:)`](setalpha(__)~74b9d8.md) — Sets the opacity level for objects drawn in a graphics context.
