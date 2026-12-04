---
title: "alphaMultiply(_:)"
path: /documentation/swiftui/graphicscontext/filter/alphamultiply(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/alphamultiply(_:)
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# alphaMultiply(_:)

*Type Method*

Returns a filter that multiplies the alpha component by a given color.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func alphaMultiply(_ color: Color) -> GraphicsContext.Filter
```

## Parameters

- `color`: The color that the filter uses for the multiplication operation.

## Return Value

A filter that multiplies the alpha component.
