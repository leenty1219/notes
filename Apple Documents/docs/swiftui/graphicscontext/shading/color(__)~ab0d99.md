---
title: "color(_:)"
path: /documentation/swiftui/graphicscontext/shading/color(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/shading/color(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# color(_:)

*Type Method*

Returns a shading instance that fills with a color.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func color(_ color: Color) -> GraphicsContext.Shading
```

## Parameters

- `color`: A [`Color`](../../color.md) instance that defines the color of the shading.

## Return Value

A shading instance filled with a color.

## See Also

### Colors

- [`color(_:red:green:blue:opacity:)`](color(__red_green_blue_opacity_)~c38d09.md) — Returns a shading instance that fills with a color in the given color space.
- [`color(_:white:opacity:)`](color(__white_opacity_)~117a92.md) — Returns a shading instance that fills with a monochrome color in the given color space.
