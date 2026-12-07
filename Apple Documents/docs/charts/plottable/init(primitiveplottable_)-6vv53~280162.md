---
title: "init(primitivePlottable:)"
path: /documentation/charts/plottable/init(primitiveplottable:)-6vv53
url: https://developer.apple.com/documentation/charts/plottable/init(primitiveplottable:)-6vv53
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(primitivePlottable:)

*Initializer*

Creates the plottable value for the underlying type, if any, that corresponds to the primitive plottable value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init?(primitivePlottable: Self.PrimitivePlottable)
```

## Discussion

This initializer fails if there is no corresponding plottable value.
