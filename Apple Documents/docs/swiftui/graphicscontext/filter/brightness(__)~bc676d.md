---
title: "brightness(_:)"
path: /documentation/swiftui/graphicscontext/filter/brightness(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/brightness(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# brightness(_:)

*Type Method*

Returns a filter that applies a brightness adjustment.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func brightness(_ amount: Double) -> GraphicsContext.Filter
```

## Parameters

- `amount`: An amount to add to the pixel’s color components.

## Return Value

A filter that applies a brightness adjustment.

## Discussion

This filter is different than `brightness` filter primitive defined by the Scalable Vector Graphics (SVG) specification. You can obtain an effect like that filter using a [`grayscale(_:)`](grayscale(__)~90f8b3.md) color multiply. However, this filter does match the [`CIColorControls`](../../../coreimage/cicolorcontrols.md) filter’s brightness adjustment.

## See Also

### Changing brightness and contrast

- [`contrast(_:)`](contrast(__)~8b2f7e.md) — Returns a filter that applies a contrast adjustment.
