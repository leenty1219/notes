---
title: "properties"
path: /documentation/appintents/entitypropertyquery/properties
url: https://developer.apple.com/documentation/appintents/entitypropertyquery/properties
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# properties

*Type Property*

The set of query properties supported by this query.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static var properties: Self.QueryProperties { get }
```

## See Also

### Specifying the queryable properties

- [`EntityPropertyQuery.QueryProperties`](queryproperties.md)
- [`EntityPropertyQuery.Property`](property.md)
- [`ComparatorMappingType`](comparatormappingtype.md) — Type produced by `EntityQueryComparator` mapping closures and supplied as input to `results`.
