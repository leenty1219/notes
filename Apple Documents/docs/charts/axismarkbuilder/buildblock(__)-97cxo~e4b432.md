---
title: "buildBlock(_:)"
path: /documentation/charts/axismarkbuilder/buildblock(_:)-97cxo
url: https://developer.apple.com/documentation/charts/axismarkbuilder/buildblock(_:)-97cxo
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# buildBlock(_:)

*Type Method*

Builds a result from multiple components.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func buildBlock<each T>(_ content: repeat each T) -> some AxisMark where repeat each T : AxisMark

```

## Parameters

- `content`: The components.
