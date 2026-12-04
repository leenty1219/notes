---
title: "Summary"
path: /documentation/foundation/progressmanager/property/summary
url: https://developer.apple.com/documentation/foundation/progressmanager/property/summary
kind: associatedtype
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# Summary

*Associated Type*

The type used for aggregated summaries of this property.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
associatedtype Summary : Equatable, Sendable
```

## Discussion

This associated type represents the type used when summarizing property values across multiple progress managers in a subtree. The currently allowed types are `Int`, `Double`, `[String?]`, `[URL?]` or `[UInt64]`.
