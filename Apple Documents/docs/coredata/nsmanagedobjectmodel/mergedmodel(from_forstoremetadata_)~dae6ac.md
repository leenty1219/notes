---
title: "mergedModel(from:forStoreMetadata:)"
path: /documentation/coredata/nsmanagedobjectmodel/mergedmodel(from:forstoremetadata:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/mergedmodel(from:forstoremetadata:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# mergedModel(from:forStoreMetadata:)

*Type Method*

Returns a merged model from a specified array for the version information in provided metadata.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func mergedModel(from bundles: [Bundle]?, forStoreMetadata metadata: [String : Any]) -> NSManagedObjectModel?
```

## Parameters

- `bundles`: An array of bundles.
- `metadata`: A dictionary containing version information from the metadata for a persistent store.

## Return Value

The managed object model used to create the store for the metadata. If a model cannot be created to match the version information specified by `metadata`, returns `nil`.

## Discussion

This method is a companion to [`mergedModel(from:)`](mergedmodel(from_)~1b68bd.md).

## See Also

### Creating a managed object model

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Initializes the managed object model using the model file at the specified URL.
- [`init()`](init().md) — Initializes an empty managed object model.
- [`mergedModel(from:)`](mergedmodel(from_)~1b68bd.md) — Returns a model created by merging all the models found in given bundles.
- [`init(byMerging:)`](init(bymerging_)~c6bd73.md) — Creates a single model from an array of existing models.
- [`init(byMerging:forStoreMetadata:)`](init(bymerging_forstoremetadata_)~7f8a1c.md) — Returns, for the version information in given metadata, a model merged from a given array of models.
