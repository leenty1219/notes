---
title: "init(entityName:managedObjectHandler:)"
path: /documentation/coredata/nsbatchinsertrequest/init(entityname:managedobjecthandler:)-7dr6p
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest/init(entityname:managedobjecthandler:)-7dr6p
kind: init
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# init(entityName:managedObjectHandler:)

*Initializer*

Creates a batch-insertion request for a named managed entity, and specifies a closure that inserts data into the entity.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
convenience init(entityName: String, managedObjectHandler handler: @escaping (NSManagedObject) -> Bool)
```

## Parameters

- `entityName`: The name of the managed entity that defines the object to create.
- `handler`: A closure that inserts data into the managed entity.

## Return Value

A batch-insertion request.

## Discussion

Core Data repeatedly calls the provided closure until it returns `true`, then finishes the request and saves the data.

## See Also

### Creating a Request

- [`init(entity:dictionaryHandler:)`](init(entity_dictionaryhandler_)~c4b623.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entity:managedObjectHandler:)`](init(entity_managedobjecthandler_)~c4a837.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that inserts data into the entity.
- [`init(entityName:dictionaryHandler:)`](init(entityname_dictionaryhandler_)-5l4ps~d9a7d4.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entity:objects:)`](init(entity_objects_)~babc21.md) — Creates a batch-insertion request for a managed entity, and provides an array of data dictionaries for insertion.
- [`init(entityName:objects:)`](init(entityname_objects_)~e5c00f.md) — Creates a batch-insertion request for a named managed entity, and provides an array of data dictionaries for insertion.
- [`init()`](init().md) — Creates a Core Data batch-insertion request. *(deprecated)*
