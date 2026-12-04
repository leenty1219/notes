---
title: "name"
path: /documentation/coredata/nspropertydescription/name
url: https://developer.apple.com/documentation/coredata/nspropertydescription/name
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# name

*Instance Property*

The name of the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var name: String { get set }
```

## Discussion

A property name cannot be the same as any no-parameter method name of `NSObject` or `NSManagedObject`. Since there are hundreds of methods on `NSObject` which may conflict with property names, you should avoid very general words (like “font”, and “color”) and words or phrases that overlap with Cocoa paradigms (such as “isEditing” and “objectSpecifier”).

### Special Considerations

Setting the name raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Accessing Features of a Property

- [`entity`](entity.md) — The entity description of the receiver.
- [`isIndexed`](isindexed.md) — A Boolean value that indicates whether the receiver should be indexed for searching. *(deprecated)*
- [`isOptional`](isoptional.md) — A Boolean value that indicates whether the receiver is optional.
- [`isTransient`](istransient.md) — A Boolean value that indicates whether the receiver is transient.
- [`userInfo`](userinfo.md) — The user info dictionary of the receiver.
