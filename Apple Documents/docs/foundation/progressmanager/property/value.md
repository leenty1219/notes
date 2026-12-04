---
title: "Value"
path: /documentation/foundation/progressmanager/property/value
url: https://developer.apple.com/documentation/foundation/progressmanager/property/value
kind: associatedtype
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# Value

*Associated Type*

The type used for individual values of this property.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
associatedtype Value : Equatable, Sendable
```

## Discussion

This associated type represents the type of property values that can be set on progress managers. Must be `Sendable` and `Equatable`. The currently allowed types are `Int`, `Double`, `String?`, `URL?` or `UInt64`.
