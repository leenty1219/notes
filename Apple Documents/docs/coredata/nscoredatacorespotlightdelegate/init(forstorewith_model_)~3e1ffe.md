---
title: "init(forStoreWith:model:)"
path: /documentation/coredata/nscoredatacorespotlightdelegate/init(forstorewith:model:)
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/init(forstorewith:model:)
kind: init
module: Core Data
platforms: "iOS 11.0+ (deprecated 15.0), iPadOS 11.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.13+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)"
---

# init(forStoreWith:model:)

*Initializer*

Creates a Core Spotlight delegate with the specified store description and managed object model.

**Availability:** iOS 11.0+ (deprecated 15.0), iPadOS 11.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.13+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0)

```swift
convenience init(forStoreWith description: NSPersistentStoreDescription, model: NSManagedObjectModel)
```

## Parameters

- `description`: An object that describes the persistent store that contains the entities to index.
- `model`: The managed object model that contains the definitions of the entities to index.

## See Also

### Creating a Core Spotlight Delegate

- [`init(forStoreWith:coordinator:)`](init(forstorewith_coordinator_)~c0c16e.md) — Creates a Core Spotlight delegate with the specified store description and coordinator.
