---
title: "SortOrder.reverse"
path: /documentation/foundation/sortorder/reverse
url: https://developer.apple.com/documentation/foundation/sortorder/reverse
kind: case
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# SortOrder.reverse

*Case*

The ordering that places the first item after the second when comparing two items using an ascending order.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
case reverse
```

## Discussion

The ordering places the first item after the second when a [`ComparisonResult`](../comparisonresult.md) of two items is [`ComparisonResult.orderedAscending`](../comparisonresult/orderedascending.md).

## See Also

### Using Sort Orders

- [`SortOrder.forward`](forward.md) — The ordering that places the first item before the second when comparing two items using an ascending order.
