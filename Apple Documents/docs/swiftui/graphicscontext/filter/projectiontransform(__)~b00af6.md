---
title: "projectionTransform(_:)"
path: /documentation/swiftui/graphicscontext/filter/projectiontransform(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/projectiontransform(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# projectionTransform(_:)

*Type Method*

Returns a filter that transforms the rasterized form of subsequent graphics primitives.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func projectionTransform(_ matrix: ProjectionTransform) -> GraphicsContext.Filter
```

## Parameters

- `matrix`: A projection transform to apply to the rasterized form of graphics primitives.

## Return Value

A filter that applies a transform.
