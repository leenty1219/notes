---
title: "init(forStoreWith:coordinator:)"
path: /documentation/coredata/nscoredatacorespotlightdelegate/init(forstorewith:coordinator:)
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/init(forstorewith:coordinator:)
kind: init
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# init(forStoreWith:coordinator:)

*Initializer*

Creates a Core Spotlight delegate with the specified store description and coordinator.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
init(forStoreWith description: NSPersistentStoreDescription, coordinator psc: NSPersistentStoreCoordinator)
```

## Parameters

- `description`: An object that describes the persistent store that contains the entities to index.
- `psc`: The persistent store coordinator, which you initialize with the managed object model that contains the definitions of the entities to index.

## Discussion

After you initialize a Core Spotlight delegate, call the [`startSpotlightIndexing()`](startspotlightindexing().md) to begin indexing your store’s contents.

> **Note**
>
>  If you initialize your Core Spotlight delegate using this method, you don’t need to set the [`NSCoreDataCoreSpotlightExporter`](../nscoredatacorespotlightexporter.md) option on the specified store description.

## See Also

### Creating a Core Spotlight Delegate

- [`init(forStoreWith:model:)`](init(forstorewith_model_)~3e1ffe.md) — Creates a Core Spotlight delegate with the specified store description and managed object model. *(deprecated)*
