---
title: "luminanceToAlpha"
path: /documentation/swiftui/graphicscontext/filter/luminancetoalpha
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/luminancetoalpha
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# luminanceToAlpha

*Type Property*

Returns a filter that sets the opacity of each pixel based on its luminance.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var luminanceToAlpha: GraphicsContext.Filter { get }
```

## Return Value

A filter that applies a luminance to alpha transformation.

## Discussion

The filter computes the luminance of each pixel and uses it to define the opacity of the result, combined with black (zero) color components.

## See Also

### Adjusting opacity

- [`alphaThreshold(min:max:color:)`](alphathreshold(min_max_color_)~c71248.md) — Returns a filter that replaces each pixel with alpha components within a range by a constant color, or transparency otherwise.
