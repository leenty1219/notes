---
title: "NSBatchUpdateRequestResultType"
path: /documentation/coredata/nsbatchupdaterequestresulttype
url: https://developer.apple.com/documentation/coredata/nsbatchupdaterequestresulttype
kind: enum
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSBatchUpdateRequestResultType

*Enumeration*

Result types for a batch-update request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum NSBatchUpdateRequestResultType
```

## Topics

### Request Types

- [`NSBatchUpdateRequestResultType.statusOnlyResultType`](nsbatchupdaterequestresulttype/statusonlyresulttype.md) — A value that indicates the return type is a Boolean value representing whether the batch-update request succeeds.
- [`NSBatchUpdateRequestResultType.updatedObjectIDsResultType`](nsbatchupdaterequestresulttype/updatedobjectidsresulttype.md) — A value that indicates the return type is an array of object IDs that corresponds to the updated rows.
- [`NSBatchUpdateRequestResultType.updatedObjectsCountResultType`](nsbatchupdaterequestresulttype/updatedobjectscountresulttype.md) — A value that indicates the return type is the number of updated rows.

### Initializers

- [`init(rawValue:)`](nsbatchupdaterequestresulttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Results

- [`result`](nsbatchupdateresult/result.md) — The result of a batch-update request, either the number of updated objects, the identifiers of the updated objects, or a status value.
- [`resultType`](nsbatchupdateresult/resulttype.md) — The type of result that Core Data returns from the request.
