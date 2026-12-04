---
title: "objectsToInsert"
path: /documentation/coredata/nsbatchinsertrequest/objectstoinsert
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest/objectstoinsert
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# objectsToInsert

*Instance Property*

An array of dictionaries that represents the objects to insert with the keys as attribute names and their assigned values.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var objectsToInsert: [[String : Any]]? { get set }
```

## See Also

### Configuring a Request

- [`dictionaryHandler`](dictionaryhandler.md) — A closure that provides a dictionary for your app to insert data into.
- [`entity`](entity.md) — The managed entity to insert data into.
- [`entityName`](entityname.md) — The name of the managed entity to insert data into.
- [`managedObjectHandler`](managedobjecthandler.md) — A closure that provides a managed object for your app to insert data into.
- [`resultType`](resulttype.md) — The type of result that Core Data returns from this request.
