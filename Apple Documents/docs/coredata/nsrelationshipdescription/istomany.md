---
title: "isToMany"
path: /documentation/coredata/nsrelationshipdescription/istomany
url: https://developer.apple.com/documentation/coredata/nsrelationshipdescription/istomany
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isToMany

*Instance Property*

Returns a Boolean value that indicates whether the relationship can contain many managed objects.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isToMany: Bool { get }
```

## Discussion

If [`maxCount`](maxcount.md) is equal to `1`, implying a to-one relationship, this property returns [`false`](../../swift/false.md); otherwise, it returns [`true`](../../swift/true.md).

## See Also

### Configuring Cardinality

- [`minCount`](mincount.md) — The minimum number of managed objects the relationship can reference.
- [`maxCount`](maxcount.md) — The maximum number of managed objects the relationship can reference.
