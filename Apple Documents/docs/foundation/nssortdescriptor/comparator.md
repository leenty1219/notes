---
title: "comparator"
path: /documentation/foundation/nssortdescriptor/comparator
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/comparator
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# comparator

*Instance Property*

The comparator for the sort descriptor.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var comparator: Comparator { get }
```

## Discussion

Call this property only for sort descriptors initialized with [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md).

## See Also

### Getting Information About a Sort Descriptor

- [`ascending`](ascending.md) — A Boolean value that indicates whether the receiver specifies sorting in ascending order.
- [`key`](key.md) — The key that specifies the property to compare during sorting.
- [`keyPath`](keypath.md) — The key path that specifies the property to compare during sorting.
- [`selector`](selector.md) — The selector for comparing objects.
