---
title: "concentric"
path: /documentation/swiftui/edge/corner/style/concentric
url: https://developer.apple.com/documentation/swiftui/edge/corner/style/concentric
kind: property
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# concentric

*Type Property*

A rounded corner style where the corner’s radius shares a center point with the container shape’s corner radius.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var concentric: Edge.Corner.Style { get }
```

## Discussion

When a corner is concentric to its container, the system calculates the corner radius to equal the container shape’s corner radius minus the distance between corners. When the system calculates a zero radius, the corner is square.
