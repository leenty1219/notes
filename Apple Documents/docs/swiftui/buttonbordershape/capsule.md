---
title: "capsule"
path: /documentation/swiftui/buttonbordershape/capsule
url: https://developer.apple.com/documentation/swiftui/buttonbordershape/capsule
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 8.0+"
---

# capsule

*Type Property*

A capsule shape.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let capsule: ButtonBorderShape
```

## Discussion

Use the [`buttonBorderShape(_:)`](../view/buttonbordershape(__)~afeaba.md) view modifier to apply the shape to bordered buttons within a view hierarchy.

> **Note**
>
> This has no effect on non-widget system buttons in macOS.

## See Also

### Getting border shapes

- [`automatic`](automatic.md) — A shape that defers to the system to determine an appropriate shape for the given context and platform.
- [`circle`](circle.md) — A circular shape.
- [`roundedRectangle`](roundedrectangle.md) — A rounded rectangle shape.
- [`roundedRectangle(radius:)`](roundedrectangle(radius_)~6881f2.md) — A rounded rectangle shape.
