---
title: "buildBlock(_:)"
path: /documentation/charts/axiscontentbuilder/buildblock(_:)-6p3cy
url: https://developer.apple.com/documentation/charts/axiscontentbuilder/buildblock(_:)-6p3cy
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# buildBlock(_:)

*Type Method*

Builds a result from multiple components.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func buildBlock<each T>(_ content: repeat each T) -> some AxisContent where repeat each T : AxisContent

```

## Parameters

- `content`: The components.
