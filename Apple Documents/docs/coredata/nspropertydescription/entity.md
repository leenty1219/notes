---
title: "entity"
path: /documentation/coredata/nspropertydescription/entity
url: https://developer.apple.com/documentation/coredata/nspropertydescription/entity
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entity

*Instance Property*

The entity description of the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
unowned(unsafe) var entity: NSEntityDescription { get }
```

## See Also

### Related Documentation

- [Core Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreData/index.html#//apple_ref/doc/uid/TP40001075)
- [`properties`](../nsentitydescription/properties.md) — An array containing the properties of the receiver.

### Accessing Features of a Property

- [`isIndexed`](isindexed.md) — A Boolean value that indicates whether the receiver should be indexed for searching. *(deprecated)*
- [`isOptional`](isoptional.md) — A Boolean value that indicates whether the receiver is optional.
- [`isTransient`](istransient.md) — A Boolean value that indicates whether the receiver is transient.
- [`name`](name.md) — The name of the receiver.
- [`userInfo`](userinfo.md) — The user info dictionary of the receiver.
