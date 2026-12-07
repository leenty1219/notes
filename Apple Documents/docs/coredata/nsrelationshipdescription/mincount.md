---
title: "minCount"
path: /documentation/coredata/nsrelationshipdescription/mincount
url: https://developer.apple.com/documentation/coredata/nsrelationshipdescription/mincount
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# minCount

*Instance Property*

The minimum number of managed objects the relationship can reference.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var minCount: Int { get set }
```

## Discussion

If you declare a relationship attribute as optional when defining your entities, the framework only enforces [`minCount`](mincount.md) and [`maxCount`](maxcount.md) when that attribute is not `nil`.

The default value is `0`.

## See Also

### Configuring Cardinality

- [`isToMany`](istomany.md) — Returns a Boolean value that indicates whether the relationship can contain many managed objects.
- [`maxCount`](maxcount.md) — The maximum number of managed objects the relationship can reference.
