---
title: "mergedModel(from:)"
path: /documentation/coredata/nsmanagedobjectmodel/mergedmodel(from:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/mergedmodel(from:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# mergedModel(from:)

*Type Method*

Returns a model created by merging all the models found in given bundles.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func mergedModel(from bundles: [Bundle]?) -> NSManagedObjectModel?
```

## Parameters

- `bundles`: An array of instances of `NSBundle` to search. If you specify `nil`, then the main bundle is searched.

## Return Value

A model created by merging all the models found in `bundles`.

## See Also

### Creating a managed object model

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Initializes the managed object model using the model file at the specified URL.
- [`init()`](init().md) — Initializes an empty managed object model.
- [`mergedModel(from:forStoreMetadata:)`](mergedmodel(from_forstoremetadata_)~dae6ac.md) — Returns a merged model from a specified array for the version information in provided metadata.
- [`init(byMerging:)`](init(bymerging_)~c6bd73.md) — Creates a single model from an array of existing models.
- [`init(byMerging:forStoreMetadata:)`](init(bymerging_forstoremetadata_)~7f8a1c.md) — Returns, for the version information in given metadata, a model merged from a given array of models.
