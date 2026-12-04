---
title: "init(byMerging:forStoreMetadata:)"
path: /documentation/coredata/nsmanagedobjectmodel/init(bymerging:forstoremetadata:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/init(bymerging:forstoremetadata:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(byMerging:forStoreMetadata:)

*Initializer*

Returns, for the version information in given metadata, a model merged from a given array of models.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(byMerging models: [NSManagedObjectModel], forStoreMetadata metadata: [String : Any])
```

## Parameters

- `models`: An array of instances of `NSManagedObjectModel`.
- `metadata`: A dictionary containing version information from the metadata for a persistent store.

## Return Value

A  merged model from `models` for the version information in `metadata`. If a model cannot be created to match the version information in `metadata`, returns `nil`.

## Discussion

This is the companion method to [`mergedModel(from:forStoreMetadata:)`](mergedmodel(from_forstoremetadata_)~dae6ac.md).

## See Also

### Creating a managed object model

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Initializes the managed object model using the model file at the specified URL.
- [`init()`](init().md) — Initializes an empty managed object model.
- [`mergedModel(from:)`](mergedmodel(from_)~1b68bd.md) — Returns a model created by merging all the models found in given bundles.
- [`mergedModel(from:forStoreMetadata:)`](mergedmodel(from_forstoremetadata_)~dae6ac.md) — Returns a merged model from a specified array for the version information in provided metadata.
- [`init(byMerging:)`](init(bymerging_)~c6bd73.md) — Creates a single model from an array of existing models.
