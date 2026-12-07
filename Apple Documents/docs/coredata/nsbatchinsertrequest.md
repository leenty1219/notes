---
title: "NSBatchInsertRequest"
path: /documentation/coredata/nsbatchinsertrequest
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest
kind: class
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSBatchInsertRequest

*Class*

A request to insert a batch of data in a persistent store.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class NSBatchInsertRequest
```

## Topics

### Creating a Request

- [`init(entity:dictionaryHandler:)`](nsbatchinsertrequest/init(entity_dictionaryhandler_)~c4b623.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entity:managedObjectHandler:)`](nsbatchinsertrequest/init(entity_managedobjecthandler_)~c4a837.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that inserts data into the entity.
- [`init(entityName:dictionaryHandler:)`](nsbatchinsertrequest/init(entityname_dictionaryhandler_)-5l4ps~d9a7d4.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entityName:managedObjectHandler:)`](nsbatchinsertrequest/init(entityname_managedobjecthandler_)-7dr6p~8ce1ba.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that inserts data into the entity.
- [`init(entity:objects:)`](nsbatchinsertrequest/init(entity_objects_)~babc21.md) — Creates a batch-insertion request for a managed entity, and provides an array of data dictionaries for insertion.
- [`init(entityName:objects:)`](nsbatchinsertrequest/init(entityname_objects_)~e5c00f.md) — Creates a batch-insertion request for a named managed entity, and provides an array of data dictionaries for insertion.
- [`init()`](nsbatchinsertrequest/init().md) — Creates a Core Data batch-insertion request. *(deprecated)*

### Configuring a Request

- [`dictionaryHandler`](nsbatchinsertrequest/dictionaryhandler.md) — A closure that provides a dictionary for your app to insert data into.
- [`entity`](nsbatchinsertrequest/entity.md) — The managed entity to insert data into.
- [`entityName`](nsbatchinsertrequest/entityname.md) — The name of the managed entity to insert data into.
- [`managedObjectHandler`](nsbatchinsertrequest/managedobjecthandler.md) — A closure that provides a managed object for your app to insert data into.
- [`objectsToInsert`](nsbatchinsertrequest/objectstoinsert.md) — An array of dictionaries that represents the objects to insert with the keys as attribute names and their assigned values.
- [`resultType`](nsbatchinsertrequest/resulttype.md) — The type of result that Core Data returns from this request.

### Initializers

- [`init(entityName:dictionaryHandler:)`](nsbatchinsertrequest/init(entityname_dictionaryhandler_)-74gtn~e7ba64.md)
- [`init(entityName:managedObjectHandler:)`](nsbatchinsertrequest/init(entityname_managedobjecthandler_)-2dgkw~d7adfa.md)

## Relationships

### Inherits From

- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Data Inserts

- [`NSBatchInsertResult`](nsbatchinsertresult.md) — The result that Core Data returns when executing a batch-insertion request.
