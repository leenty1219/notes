---
title: "init(red:green:blue:colorSpace:)"
path: /documentation/coreimage/cicolor/init(red:green:blue:colorspace:)-6d8o
url: https://developer.apple.com/documentation/coreimage/cicolor/init(red:green:blue:colorspace:)-6d8o
kind: init
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+"
---

# init(red:green:blue:colorSpace:)

*Initializer*

Initialize a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+

```swift
convenience init?(red: CGFloat, green: CGFloat, blue: CGFloat, colorSpace: CGColorSpace)
```

## Parameters

- `red`: The color’s unpremultiplied red component value.
- `green`: The color’s unpremultiplied green component value.
- `blue`: The color’s unpremultiplied blue component value.
- `colorSpace`: The color’s `CGColorSpace` which must have `kCGColorSpaceModelRGB`.

## Return Value

 An initialized [`CIColor`](../cicolor.md) instance.

## Discussion

This will return null if the `CGColorSpace` is not `kCGColorSpaceModelRGB`. The RGB values can be outside the `0...1` range if the `CGColorSpace` is unclamped.
