---
title: "init(contentsOf:)"
path: /documentation/coredata/nsmappingmodel/init(contentsof:)
url: https://developer.apple.com/documentation/coredata/nsmappingmodel/init(contentsof:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOf:)

*Initializer*

Returns a mapping model initialized from a given URL.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(contentsOf url: URL?)
```

## Parameters

- `url`: The location of an archived mapping model.

## Return Value

A mapping model initialized from `url`.

## See Also

### Creating a Mapping

- [`init(from:forSourceModel:destinationModel:)`](init(from_forsourcemodel_destinationmodel_)~b8ee8d.md) — Returns the mapping model that will translate data from the source to the destination model.
- [`inferredMappingModel(forSourceModel:destinationModel:)`](inferredmappingmodel(forsourcemodel_destinationmodel_)~75c109.md) — Returns a newly created mapping model that will migrate data from the source to the destination model.
