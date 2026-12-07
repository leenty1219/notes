---
title: "init(entity:dictionaryHandler:)"
path: /documentation/coredata/nsbatchinsertrequest/init(entity:dictionaryhandler:)
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest/init(entity:dictionaryhandler:)
kind: init
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(entity:dictionaryHandler:)

*Initializer*

Creates a batch-insertion request for a managed entity, and specifies a closure that provides data dictionaries for insertion.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
convenience init(entity: NSEntityDescription, dictionaryHandler handler: @escaping (NSMutableDictionary) -> Bool)
```

## Parameters

- `entity`: A managed entity to insert data into.
- `handler`: A closure that provides a dictionary that represents an object to insert. The dictionary contains an attribute name key and a value.

## Return Value

A batch-insertion request.

## Discussion

Core Data repeatedly calls the provided closure until it returns `true`, then finishes the request and saves the data.

## See Also

### Creating a Request

- [`init(entity:managedObjectHandler:)`](init(entity_managedobjecthandler_)~c4a837.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that inserts data into the entity.
- [`init(entityName:dictionaryHandler:)`](init(entityname_dictionaryhandler_)-5l4ps~d9a7d4.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entityName:managedObjectHandler:)`](init(entityname_managedobjecthandler_)-7dr6p~8ce1ba.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that inserts data into the entity.
- [`init(entity:objects:)`](init(entity_objects_)~babc21.md) — Creates a batch-insertion request for a managed entity, and provides an array of data dictionaries for insertion.
- [`init(entityName:objects:)`](init(entityname_objects_)~e5c00f.md) — Creates a batch-insertion request for a named managed entity, and provides an array of data dictionaries for insertion.
- [`init()`](init().md) — Creates a Core Data batch-insertion request. *(deprecated)*
