---
title: "init(byMerging:)"
path: /documentation/coredata/nsmanagedobjectmodel/init(bymerging:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/init(bymerging:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(byMerging:)

*Initializer*

Creates a single model from an array of existing models.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(byMerging models: [NSManagedObjectModel]?)
```

## Parameters

- `models`: An array of instances of `NSManagedObjectModel`.

## Return Value

A single model made by combining the models in `models`.

## Discussion

You use this method to combine multiple models (typically from different frameworks) into one.

## See Also

### Creating a managed object model

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Initializes the managed object model using the model file at the specified URL.
- [`init()`](init().md) — Initializes an empty managed object model.
- [`mergedModel(from:)`](mergedmodel(from_)~1b68bd.md) — Returns a model created by merging all the models found in given bundles.
- [`mergedModel(from:forStoreMetadata:)`](mergedmodel(from_forstoremetadata_)~dae6ac.md) — Returns a merged model from a specified array for the version information in provided metadata.
- [`init(byMerging:forStoreMetadata:)`](init(bymerging_forstoremetadata_)~7f8a1c.md) — Returns, for the version information in given metadata, a model merged from a given array of models.
