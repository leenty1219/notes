---
title: "buildBlock(_:)"
path: /documentation/charts/chartcontentbuilder/buildblock(_:)-51ukk
url: https://developer.apple.com/documentation/charts/chartcontentbuilder/buildblock(_:)-51ukk
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# buildBlock(_:)

*Type Method*

Builds a result from multiple components.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func buildBlock<each C>(_ content: repeat each C) -> some ChartContent where repeat each C : ChartContent

```

## Parameters

- `content`: The components.
