---
title: "includesSubentities"
path: /documentation/coredata/nsfetchrequest/includessubentities
url: https://developer.apple.com/documentation/coredata/nsfetchrequest/includessubentities
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# includesSubentities

*Instance Property*

A Boolean value that indicates whether the fetch request includes subentities in the results.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var includesSubentities: Bool { get set }
```

## Discussion

The value is [`true`](../../swift/true.md) if the request will include all subentities of the entity for the request; otherwise it is [`false`](../../swift/false.md). The default is [`true`](../../swift/true.md).

## See Also

### Managing the Fetch Request’s Entity

- [`init(entityName:)`](init(entityname_)-5anoo~bbf24a.md) — Returns a fetch request configured with a given entity name.
- [`init()`](init().md) — Creates a new fetch request.
- [`entityName`](entityname.md) — The name of the entity the request is configured to fetch.
- [`entity`](entity.md) — The entity specified for the fetch request.
- [`NSFetchRequestResultType`](../nsfetchrequestresulttype.md) — Constants that specify the possible result types a fetch request can return.
