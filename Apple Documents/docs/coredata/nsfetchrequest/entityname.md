---
title: "entityName"
path: /documentation/coredata/nsfetchrequest/entityname
url: https://developer.apple.com/documentation/coredata/nsfetchrequest/entityname
kind: property
module: Core Data
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entityName

*Instance Property*

The name of the entity the request is configured to fetch.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entityName: String? { get }
```

## Discussion

The entity name property is populated whenever the NSFetchRequest is created with `NSFetchRequest/init(entityName:)` or [`init(entityName:)`](init(entityname_)-5anoo~bbf24a.md).

## See Also

### Managing the Fetch Request’s Entity

- [`init(entityName:)`](init(entityname_)-5anoo~bbf24a.md) — Returns a fetch request configured with a given entity name.
- [`init()`](init().md) — Creates a new fetch request.
- [`entity`](entity.md) — The entity specified for the fetch request.
- [`includesSubentities`](includessubentities.md) — A Boolean value that indicates whether the fetch request includes subentities in the results.
- [`NSFetchRequestResultType`](../nsfetchrequestresulttype.md) — Constants that specify the possible result types a fetch request can return.
