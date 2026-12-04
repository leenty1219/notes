---
title: "setShadow(offset:blur:)"
path: /documentation/coregraphics/cgcontext/setshadow(offset:blur:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setshadow(offset:blur:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setShadow(offset:blur:)

*Instance Method*

Enables shadowing in a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setShadow(offset: CGSize, blur: CGFloat)
```

## Parameters

- `offset`: Specifies a translation of the context’s coordinate system, to establish an offset for the shadow (`{0,0}` specifies a light source immediately above the screen).
- `blur`: A non-negative number specifying the amount of blur.

## Discussion

Shadow parameters are part of the graphics state in a context. After shadowing is set, all objects drawn are shadowed using a black color with 1/3 alpha (in effect, RGBA = `{0, 0, 0, 1.0/3.0}`) in the DeviceRGB color space.

To turn off shadowing:

- Use the standard save/restore mechanism for the graphics state.
- Use [`setShadow(offset:blur:color:)`](setshadow(offset_blur_color_)~643fe7.md) to set the shadow color to a fully transparent color (or pass `NULL` as the color).

## See Also

### Setting Fill, Stroke, and Shadow Colors

- [`setFillColor(_:)`](setfillcolor(__)-8lhn8~a9ea39.md) — Sets the current fill color in a graphics context, using a CGColor.
- [`setFillColor(_:)`](setfillcolor(__)-756dy~8ee393.md) — Sets the current fill color.
- [`setFillColor(cyan:magenta:yellow:black:alpha:)`](setfillcolor(cyan_magenta_yellow_black_alpha_)~e5005a.md) — Sets the current fill color to a value in the DeviceCMYK color space.
- [`setFillColor(gray:alpha:)`](setfillcolor(gray_alpha_)~61a553.md) — Sets the current fill color to a value in the DeviceGray color space.
- [`setFillColor(red:green:blue:alpha:)`](setfillcolor(red_green_blue_alpha_)~e28709.md) — Sets the current fill color to a value in the DeviceRGB color space.
- [`setFillColorSpace(_:)`](setfillcolorspace(__)~634a4b.md) — Sets the fill color space in a graphics context.
- [`setShadow(offset:blur:color:)`](setshadow(offset_blur_color_)~643fe7.md) — Enables shadowing with color a graphics context.
- [`setStrokeColor(_:)`](setstrokecolor(__)-1sskg~c92b53.md) — Sets the current stroke color in a context, using a CGColor.
- [`setStrokeColor(_:)`](setstrokecolor(__)-4pd8p~ac6646.md) — Sets the current stroke color.
- [`setStrokeColor(cyan:magenta:yellow:black:alpha:)`](setstrokecolor(cyan_magenta_yellow_black_alpha_)~f3c3b4.md) — Sets the current stroke color to a value in the DeviceCMYK color space.
- [`setStrokeColor(gray:alpha:)`](setstrokecolor(gray_alpha_)~3f3e2f.md) — Sets the current stroke color to a value in the DeviceGray color space.
- [`setStrokeColor(red:green:blue:alpha:)`](setstrokecolor(red_green_blue_alpha_)~638887.md) — Sets the current stroke color to a value in the DeviceRGB color space.
- [`setStrokeColorSpace(_:)`](setstrokecolorspace(__)~bf5fc4.md) — Sets the stroke color space in a graphics context.
- [`setStrokePattern(_:colorComponents:)`](setstrokepattern(__colorcomponents_)~fbacc8.md) — Sets the stroke pattern in the specified graphics context.
- [`setAlpha(_:)`](setalpha(__)~74b9d8.md) — Sets the opacity level for objects drawn in a graphics context.
