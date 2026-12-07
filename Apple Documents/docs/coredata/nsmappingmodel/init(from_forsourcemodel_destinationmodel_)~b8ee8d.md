---
title: "init(from:forSourceModel:destinationModel:)"
path: /documentation/coredata/nsmappingmodel/init(from:forsourcemodel:destinationmodel:)
url: https://developer.apple.com/documentation/coredata/nsmappingmodel/init(from:forsourcemodel:destinationmodel:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(from:forSourceModel:destinationModel:)

*Initializer*

Returns the mapping model that will translate data from the source to the destination model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(from bundles: [Bundle]?, forSourceModel sourceModel: NSManagedObjectModel?, destinationModel: NSManagedObjectModel?)
```

## Parameters

- `bundles`: An array of bundles in which to search for mapping models.
- `sourceModel`: The managed object model for the source store.
- `destinationModel`: The managed object model for the destination store.

## Return Value

Returns the mapping model to translate data from `sourceModel` to `destinationModel`. If a suitable mapping model cannot be found, returns `nil`.

## Discussion

This method is a companion to the [`mergedModel(from:)`](../nsmanagedobjectmodel/mergedmodel(from_)~1b68bd.md) and [`mergedModel(from:forStoreMetadata:)`](../nsmanagedobjectmodel/mergedmodel(from_forstoremetadata_)~dae6ac.md) methods. In this case, the framework uses the version information from the models to locate the appropriate mapping model in the available bundles.

## See Also

### Related Documentation

- [Core Data Model Versioning and Data Migration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreDataVersioning/Articles/Introduction.html#//apple_ref/doc/uid/TP40004399)

### Creating a Mapping

- [`inferredMappingModel(forSourceModel:destinationModel:)`](inferredmappingmodel(forsourcemodel_destinationmodel_)~75c109.md) — Returns a newly created mapping model that will migrate data from the source to the destination model.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Returns a mapping model initialized from a given URL.
