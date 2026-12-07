---
title: "managedObjectModel"
path: /documentation/coredata/nsentitydescription/managedobjectmodel
url: https://developer.apple.com/documentation/coredata/nsentitydescription/managedobjectmodel
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# managedObjectModel

*Instance Property*

The managed object model with which the receiver is associated.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
unowned(unsafe) var managedObjectModel: NSManagedObjectModel { get }
```

## See Also

### Related Documentation

- [`setEntities(_:forConfigurationName:)`](../nsmanagedobjectmodel/setentities(__forconfigurationname_)~8ef662.md) — Associates the specified entities with the model using the given configuration name.
- [`entities`](../nsmanagedobjectmodel/entities.md) — The entities in the model.

### Getting descriptive information

- [`name`](name.md) — The entity name of the receiver.
- [`managedObjectClassName`](managedobjectclassname.md) — The name of the class that represents the receiver’s entity.
- [`renamingIdentifier`](renamingidentifier.md) — The renaming identifier for the receiver.
- [`isAbstract`](isabstract.md) — A Boolean value that indicates whether the receiver represents an abstract entity.
- [`userInfo`](userinfo.md) — The user info dictionary of the receiver.
- [`coreSpotlightDisplayNameExpression`](corespotlightdisplaynameexpression.md) — The expression that computes the CoreSpotlight display name for instances of the entity.
