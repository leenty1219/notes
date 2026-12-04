---
title: "NSFetchRequestResultType"
path: /documentation/coredata/nsfetchrequestresulttype
url: https://developer.apple.com/documentation/coredata/nsfetchrequestresulttype
kind: struct
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSFetchRequestResultType

*Structure*

Constants that specify the possible result types a fetch request can return.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct NSFetchRequestResultType
```

## Overview

These constants are used by [`resultType`](nsfetchrequest/resulttype.md).

## Topics

### Result Types

- [`managedObjectResultType`](nsfetchrequestresulttype/managedobjectresulttype.md) — The request returns managed objects.
- [`managedObjectIDResultType`](nsfetchrequestresulttype/managedobjectidresulttype.md) — The request returns managed object IDs.
- [`dictionaryResultType`](nsfetchrequestresulttype/dictionaryresulttype.md) — The request returns dictionaries.
- [`countResultType`](nsfetchrequestresulttype/countresulttype.md) — The request returns the count of the objects that match the request.

### Initializers

- [`init(rawValue:)`](nsfetchrequestresulttype/init(rawvalue_)~856649.md) — Creates a fetch request result type using the specified raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Managing the Fetch Request’s Entity

- [`init(entityName:)`](nsfetchrequest/init(entityname_)-5anoo~bbf24a.md) — Returns a fetch request configured with a given entity name.
- [`init()`](nsfetchrequest/init().md) — Creates a new fetch request.
- [`entityName`](nsfetchrequest/entityname.md) — The name of the entity the request is configured to fetch.
- [`entity`](nsfetchrequest/entity.md) — The entity specified for the fetch request.
- [`includesSubentities`](nsfetchrequest/includessubentities.md) — A Boolean value that indicates whether the fetch request includes subentities in the results.
