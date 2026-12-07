---
title: "isOptional"
path: /documentation/coredata/nspropertydescription/isoptional
url: https://developer.apple.com/documentation/coredata/nspropertydescription/isoptional
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isOptional

*Instance Property*

A Boolean value that indicates whether the receiver is optional.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isOptional: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the receiver is optional, otherwise [`false`](../../swift/false.md). The optionality flag specifies whether a property’s value can be `nil` before an object can be saved to a persistent store.

### Special Considerations

Setting this property raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Accessing Features of a Property

- [`entity`](entity.md) — The entity description of the receiver.
- [`isIndexed`](isindexed.md) — A Boolean value that indicates whether the receiver should be indexed for searching. *(deprecated)*
- [`isTransient`](istransient.md) — A Boolean value that indicates whether the receiver is transient.
- [`name`](name.md) — The name of the receiver.
- [`userInfo`](userinfo.md) — The user info dictionary of the receiver.
