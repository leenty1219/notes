---
title: "setStrokePattern(_:colorComponents:)"
path: /documentation/coregraphics/cgcontext/setstrokepattern(_:colorcomponents:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setstrokepattern(_:colorcomponents:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setStrokePattern(_:colorComponents:)

*Instance Method*

Sets the stroke pattern in the specified graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setStrokePattern(_ pattern: CGPattern, colorComponents components: UnsafePointer<CGFloat>)
```

## Parameters

- `pattern`: A pattern for stroking. In Objective-C, the object is retained; upon return, you may safely release it.
- `components`: If the specified pattern is an uncolored (or masking) pattern, pass an array of intensity values that specify the color to use when the pattern is painted. The number of array elements must equal the number of components in the base space of the stroke pattern color space, plus an additional component for the alpha value.

  If the specified pattern is a color pattern, pass an alpha value.

## Discussion

The current stroke color space must be a pattern color space. Otherwise, the result of calling this function is undefined. If you want to set a stroke color, not a stroke pattern, use [`setStrokeColor(_:)`](setstrokecolor(__)-1sskg~c92b53.md).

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
- [`setStrokeColor(red:green:blue:alpha:)`](setstrokecolor(red_green_blue_alpha_)~638887.md) — Sets the current stroke color to a value in the DeviceRGB color space.
- [`setStrokeColorSpace(_:)`](setstrokecolorspace(__)~bf5fc4.md) — Sets the stroke color space in a graphics context.
- [`setAlpha(_:)`](setalpha(__)~74b9d8.md) — Sets the opacity level for objects drawn in a graphics context.
