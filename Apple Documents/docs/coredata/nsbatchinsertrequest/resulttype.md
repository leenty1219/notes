---
title: "resultType"
path: /documentation/coredata/nsbatchinsertrequest/resulttype
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest/resulttype
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# resultType

*Instance Property*

The type of result that Core Data returns from this request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var resultType: NSBatchInsertRequestResultType { get set }
```

## Discussion

The default is [`NSBatchInsertRequestResultType.statusOnly`](../nsbatchinsertrequestresulttype/statusonly.md).

## See Also

### Configuring a Request

- [`dictionaryHandler`](dictionaryhandler.md) — A closure that provides a dictionary for your app to insert data into.
- [`entity`](entity.md) — The managed entity to insert data into.
- [`entityName`](entityname.md) — The name of the managed entity to insert data into.
- [`managedObjectHandler`](managedobjecthandler.md) — A closure that provides a managed object for your app to insert data into.
- [`objectsToInsert`](objectstoinsert.md) — An array of dictionaries that represents the objects to insert with the keys as attribute names and their assigned values.
