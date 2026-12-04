---
title: "subscript(_:)"
path: /documentation/foundation/attributedynamiclookup/subscript(_:)
url: https://developer.apple.com/documentation/foundation/attributedynamiclookup/subscript(_:)
kind: subscript
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(_:)

*Instance Subscript*

Returns an attributed string key that corresponds to a specified type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript<T>(_: T.Type) -> T where T : AttributedStringKey { get }
```
