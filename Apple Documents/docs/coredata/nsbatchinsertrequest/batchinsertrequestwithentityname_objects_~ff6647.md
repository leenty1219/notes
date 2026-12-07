---
title: "batchInsertRequestWithEntityName:objects:"
path: /documentation/coredata/nsbatchinsertrequest/batchinsertrequestwithentityname:objects:
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest/batchinsertrequestwithentityname:objects:
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# batchInsertRequestWithEntityName:objects:

*Type Method*

Creates a batch-insertion request for a named managed entity, and provides an array of data dictionaries for insertion.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
+ (instancetype) batchInsertRequestWithEntityName:(NSString *) entityName objects:(NSArray<NSDictionary<NSString *,id> *> *) dictionaries;
```

## Parameters

- `entityName`: The name of a managed entity to insert data into.
- `dictionaries`: An array of dictionaries that represents the objects to insert. Each dictionary contains an attribute name key and a value.

## Return Value

A batch-insertion request.

## See Also

### Creating a Request

- [`init(entity:dictionaryHandler:)`](init(entity_dictionaryhandler_)~c4b623.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entity:managedObjectHandler:)`](init(entity_managedobjecthandler_)~c4a837.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that inserts data into the entity.
- [`init(entityName:dictionaryHandler:)`](init(entityname_dictionaryhandler_)-5l4ps~d9a7d4.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entityName:managedObjectHandler:)`](init(entityname_managedobjecthandler_)-7dr6p~8ce1ba.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that inserts data into the entity.
- [`init(entity:objects:)`](init(entity_objects_)~babc21.md) — Creates a batch-insertion request for a managed entity, and provides an array of data dictionaries for insertion.
- [`init(entityName:objects:)`](init(entityname_objects_)~e5c00f.md) — Creates a batch-insertion request for a named managed entity, and provides an array of data dictionaries for insertion.
- [`init()`](init().md) — Creates a Core Data batch-insertion request. *(deprecated)*
