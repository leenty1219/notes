---
title: "countLimit"
path: /documentation/foundation/nscache/countlimit
url: https://developer.apple.com/documentation/foundation/nscache/countlimit
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# countLimit

*Instance Property*

The maximum number of objects the cache should hold.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var countLimit: Int { get set }
```

## Discussion

If `0`, there is no count limit. The default value is `0`.

This is not a strict limit—if the cache goes over the limit, an object in the cache could be evicted instantly, later, or possibly never, depending on the implementation details of the cache.

## See Also

### Managing Cache Size

- [`totalCostLimit`](totalcostlimit.md) — The maximum total cost that the cache can hold before it starts evicting objects.
