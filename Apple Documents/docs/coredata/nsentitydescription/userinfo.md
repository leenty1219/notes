---
title: "userInfo"
path: /documentation/coredata/nsentitydescription/userinfo
url: https://developer.apple.com/documentation/coredata/nsentitydescription/userinfo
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

Setting the user info dictionary raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Getting descriptive information

- [`name`](name.md) — The entity name of the receiver.
- [`managedObjectModel`](managedobjectmodel.md) — The managed object model with which the receiver is associated.
- [`managedObjectClassName`](managedobjectclassname.md) — The name of the class that represents the receiver’s entity.
- [`renamingIdentifier`](renamingidentifier.md) — The renaming identifier for the receiver.
- [`isAbstract`](isabstract.md) — A Boolean value that indicates whether the receiver represents an abstract entity.
- [`coreSpotlightDisplayNameExpression`](corespotlightdisplaynameexpression.md) — The expression that computes the CoreSpotlight display name for instances of the entity.
