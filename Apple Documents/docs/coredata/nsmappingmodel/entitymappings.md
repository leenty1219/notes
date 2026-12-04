---
title: "entityMappings"
path: /documentation/coredata/nsmappingmodel/entitymappings
url: https://developer.apple.com/documentation/coredata/nsmappingmodel/entitymappings
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entityMappings

*Instance Property*

The entity mappings for the mapping model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entityMappings: [NSEntityMapping]! { get set }
```

## Discussion

The order of the mappings in the array determines the order in which they will be processed during migration.

## See Also

### Managing Entity Mappings

- [`entityMappingsByName`](entitymappingsbyname.md) — The entity mappings for the mapping model, keyed by name.
