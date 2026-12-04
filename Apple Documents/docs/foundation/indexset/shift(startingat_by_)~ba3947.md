---
title: "shift(startingAt:by:)"
path: /documentation/foundation/indexset/shift(startingat:by:)
url: https://developer.apple.com/documentation/foundation/indexset/shift(startingat:by:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# shift(startingAt:by:)

*Instance Method*

For a positive delta, shifts the indexes in [index, INT_MAX] to the right, thereby inserting an “empty space” [index, delta], for a negative delta, shifts the indexes in [index, INT_MAX] to the left, thereby deleting the indexes in the range [index - delta, delta].

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func shift(startingAt integer: IndexSet.Element, by delta: Int)
```
