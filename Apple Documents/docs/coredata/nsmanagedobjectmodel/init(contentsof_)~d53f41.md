---
title: "init(contentsOf:)"
path: /documentation/coredata/nsmanagedobjectmodel/init(contentsof:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/init(contentsof:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOf:)

*Initializer*

Initializes the managed object model using the model file at the specified URL.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(contentsOf url: URL)
```

## Parameters

- `url`: An URL object specifying the location of a model file.

## Return Value

A managed object model initialized using the file at `url`.

## See Also

### Related Documentation

- [Core Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreData/index.html#//apple_ref/doc/uid/TP40001075)
- [Core Data Model Versioning and Data Migration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreDataVersioning/Articles/Introduction.html#//apple_ref/doc/uid/TP40004399)

### Creating a managed object model

- [`init()`](init().md) — Initializes an empty managed object model.
- [`mergedModel(from:)`](mergedmodel(from_)~1b68bd.md) — Returns a model created by merging all the models found in given bundles.
- [`mergedModel(from:forStoreMetadata:)`](mergedmodel(from_forstoremetadata_)~dae6ac.md) — Returns a merged model from a specified array for the version information in provided metadata.
- [`init(byMerging:)`](init(bymerging_)~c6bd73.md) — Creates a single model from an array of existing models.
- [`init(byMerging:forStoreMetadata:)`](init(bymerging_forstoremetadata_)~7f8a1c.md) — Returns, for the version information in given metadata, a model merged from a given array of models.
