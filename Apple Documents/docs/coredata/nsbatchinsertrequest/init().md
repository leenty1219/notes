---
title: "init()"
path: /documentation/coredata/nsbatchinsertrequest/init()
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequest/init()
kind: init
module: Core Data
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.15+ (deprecated 11.0), tvOS 13.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 7.0)"
---

# init()

*Initializer*

Creates a Core Data batch-insertion request.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.15+ (deprecated 11.0), tvOS 13.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 7.0)

```swift
convenience init()
```

## See Also

### Creating a Request

- [`init(entity:dictionaryHandler:)`](init(entity_dictionaryhandler_)~c4b623.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entity:managedObjectHandler:)`](init(entity_managedobjecthandler_)~c4a837.md) — Creates a batch-insertion request for a managed entity, and specifies a closure that inserts data into the entity.
- [`init(entityName:dictionaryHandler:)`](init(entityname_dictionaryhandler_)-5l4ps~d9a7d4.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that provides data dictionaries for insertion.
- [`init(entityName:managedObjectHandler:)`](init(entityname_managedobjecthandler_)-7dr6p~8ce1ba.md) — Creates a batch-insertion request for a named managed entity, and specifies a closure that inserts data into the entity.
- [`init(entity:objects:)`](init(entity_objects_)~babc21.md) — Creates a batch-insertion request for a managed entity, and provides an array of data dictionaries for insertion.
- [`init(entityName:objects:)`](init(entityname_objects_)~e5c00f.md) — Creates a batch-insertion request for a named managed entity, and provides an array of data dictionaries for insertion.
