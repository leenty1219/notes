---
title: "entity"
path: /documentation/coredata/nsfetchrequest/entity
url: https://developer.apple.com/documentation/coredata/nsfetchrequest/entity
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entity

*Instance Property*

The entity specified for the fetch request.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entity: NSEntityDescription? { get set }
```

## Discussion

When an [`NSFetchRequest`](../nsfetchrequest.md) instance is created with `init()`, it is expected that the [`entity`](../nspropertydescription/entity.md) property will be set.  If this property is not set, the fetch request fails upon execution.

## See Also

### Managing the Fetch Request’s Entity

- [`init(entityName:)`](init(entityname_)-5anoo~bbf24a.md) — Returns a fetch request configured with a given entity name.
- [`init()`](init().md) — Creates a new fetch request.
- [`entityName`](entityname.md) — The name of the entity the request is configured to fetch.
- [`includesSubentities`](includessubentities.md) — A Boolean value that indicates whether the fetch request includes subentities in the results.
- [`NSFetchRequestResultType`](../nsfetchrequestresulttype.md) — Constants that specify the possible result types a fetch request can return.
