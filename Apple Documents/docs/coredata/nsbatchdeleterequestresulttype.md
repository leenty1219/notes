---
title: "NSBatchDeleteRequestResultType"
path: /documentation/coredata/nsbatchdeleterequestresulttype
url: https://developer.apple.com/documentation/coredata/nsbatchdeleterequestresulttype
kind: enum
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSBatchDeleteRequestResultType

*Enumeration*

The types of result a batch delete request can provide when it executes.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum NSBatchDeleteRequestResultType
```

## Topics

### Result Types

- [`NSBatchDeleteRequestResultType.resultTypeCount`](nsbatchdeleterequestresulttype/resulttypecount.md) — Returns the number of managed objects the request deletes.
- [`NSBatchDeleteRequestResultType.resultTypeObjectIDs`](nsbatchdeleterequestresulttype/resulttypeobjectids.md) — Returns an array of the deleted managed objects’ identifiers.
- [`NSBatchDeleteRequestResultType.resultTypeStatusOnly`](nsbatchdeleterequestresulttype/resulttypestatusonly.md) — Returns a Boolean value that indicates if the request succeeds.

### Initializers

- [`init(rawValue:)`](nsbatchdeleterequestresulttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the Result Type

- [`resultType`](nsbatchdeleterequest/resulttype.md) — The type of result the request provides when it executes.
