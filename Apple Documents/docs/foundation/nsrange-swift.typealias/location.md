---
title: "location"
path: /documentation/foundation/nsrange-swift.typealias/location
url: https://developer.apple.com/documentation/foundation/nsrange-swift.typealias/location
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# location

*Instance Property*

The index of the first member of the range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var location: Int
```

## Discussion

The minimum first index is `0`, as in C arrays. For type compatibility with the rest of the system, the maximum value you should use for the location is `LONG_MAX`.

## See Also

### Accessing range properties

- [`length`](length.md) — The number of items in the range.
