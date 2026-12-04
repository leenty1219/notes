---
title: "managedObjectHandler"
path: /documentation/coredata/nsbatchinsertrequest/managedobjecthandler
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest/managedobjecthandler
kind: property
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# managedObjectHandler

*Instance Property*

A closure that provides a managed object for your app to insert data into.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var managedObjectHandler: ((NSManagedObject) -> Bool)? { get set }
```

## See Also

### Configuring a Request

- [`dictionaryHandler`](dictionaryhandler.md) — A closure that provides a dictionary for your app to insert data into.
- [`entity`](entity.md) — The managed entity to insert data into.
- [`entityName`](entityname.md) — The name of the managed entity to insert data into.
- [`objectsToInsert`](objectstoinsert.md) — An array of dictionaries that represents the objects to insert with the keys as attribute names and their assigned values.
- [`resultType`](resulttype.md) — The type of result that Core Data returns from this request.
