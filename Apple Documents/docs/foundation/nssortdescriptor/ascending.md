---
title: "ascending"
path: /documentation/foundation/nssortdescriptor/ascending
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/ascending
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ascending

*Instance Property*

A Boolean value that indicates whether the receiver specifies sorting in ascending order.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var ascending: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver specifies sorting in ascending order, otherwise [`false`](../../swift/false.md).

## See Also

### Getting Information About a Sort Descriptor

- [`key`](key.md) — The key that specifies the property to compare during sorting.
- [`keyPath`](keypath.md) — The key path that specifies the property to compare during sorting.
- [`selector`](selector.md) — The selector for comparing objects.
- [`comparator`](comparator.md) — The comparator for the sort descriptor.
