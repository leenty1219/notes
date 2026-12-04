---
title: "userInfo"
path: /documentation/coredata/nspropertydescription/userinfo
url: https://developer.apple.com/documentation/coredata/nspropertydescription/userinfo
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

The user info dictionary of the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: [AnyHashable : Any]? { get set }
```

## Discussion

Setting the user info raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Accessing Features of a Property

- [`entity`](entity.md) — The entity description of the receiver.
- [`isIndexed`](isindexed.md) — A Boolean value that indicates whether the receiver should be indexed for searching. *(deprecated)*
- [`isOptional`](isoptional.md) — A Boolean value that indicates whether the receiver is optional.
- [`isTransient`](istransient.md) — A Boolean value that indicates whether the receiver is transient.
- [`name`](name.md) — The name of the receiver.
