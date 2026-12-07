---
title: "isIndexed"
path: /documentation/coredata/nspropertydescription/isindexed
url: https://developer.apple.com/documentation/coredata/nspropertydescription/isindexed
kind: property
module: Core Data
platforms: "iOS 3.0+ (deprecated 11.0), iPadOS 3.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# isIndexed

*Instance Property*

A Boolean value that indicates whether the receiver should be indexed for searching.

**Availability:** iOS 3.0+ (deprecated 11.0), iPadOS 3.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```swift
var isIndexed: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the receiver should be indexed for searching, otherwise [`false`](../../swift/false.md). Object stores can optionally use this information upon store creation for operations such as defining indexes.

### Special Considerations

Setting this property raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Accessing Features of a Property

- [`entity`](entity.md) — The entity description of the receiver.
- [`isOptional`](isoptional.md) — A Boolean value that indicates whether the receiver is optional.
- [`isTransient`](istransient.md) — A Boolean value that indicates whether the receiver is transient.
- [`name`](name.md) — The name of the receiver.
- [`userInfo`](userinfo.md) — The user info dictionary of the receiver.
