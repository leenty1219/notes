---
title: "init(colors:center:angle:)"
path: /documentation/swiftui/angulargradient/init(colors:center:angle:)
url: https://developer.apple.com/documentation/swiftui/angulargradient/init(colors:center:angle:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(colors:center:angle:)

*Initializer*

Creates a conic gradient from a collection of colors that completes a full turn.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) nonisolated init(colors: [Color], center: UnitPoint, angle: Angle = .zero)
```

## See Also

### Creating a full rotation angular gradient

- [`init(gradient:center:angle:)`](init(gradient_center_angle_)~1b52d9.md) — Creates a conic gradient that completes a full turn.
- [`init(stops:center:angle:)`](init(stops_center_angle_)~424ad8.md) — Creates a conic gradient from a collection of color stops that completes a full turn.
