---
title: "inferredMappingModel(forSourceModel:destinationModel:)"
path: /documentation/coredata/nsmappingmodel/inferredmappingmodel(forsourcemodel:destinationmodel:)
url: https://developer.apple.com/documentation/coredata/nsmappingmodel/inferredmappingmodel(forsourcemodel:destinationmodel:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# inferredMappingModel(forSourceModel:destinationModel:)

*Type Method*

Returns a newly created mapping model that will migrate data from the source to the destination model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func inferredMappingModel(forSourceModel sourceModel: NSManagedObjectModel, destinationModel: NSManagedObjectModel) throws -> NSMappingModel
```

## Parameters

- `sourceModel`: The source managed object model.
- `destinationModel`: The destination managed object model.

## Return Value

A newly-created mapping model to migrate data from the source to the destination model. If the mapping model can not be created, returns `nil`.

## Mentioned in

- [Migrating your data model automatically](../migrating-your-data-model-automatically.md)

## Discussion

A model will be created only if all changes are simple enough to be able to reasonably infer a mapping (for example, removing or renaming an attribute, adding an optional attribute or relationship, or adding renaming or deleting an entity). Element IDs are used to track renamed properties and entities.

## See Also

### Creating a Mapping

- [`init(from:forSourceModel:destinationModel:)`](init(from_forsourcemodel_destinationmodel_)~b8ee8d.md) — Returns the mapping model that will translate data from the source to the destination model.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Returns a mapping model initialized from a given URL.
