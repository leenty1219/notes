---
title: "NSBatchInsertRequestResultType"
path: /documentation/coredata/nsbatchinsertrequestresulttype
url: https://developer.apple.com/documentation/coredata/nsbatchinsertrequestresulttype
kind: enum
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSBatchInsertRequestResultType

*Enumeration*

Result types for a batch-insertion request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum NSBatchInsertRequestResultType
```

## Topics

### Request Types

- [`NSBatchInsertRequestResultType.statusOnly`](nsbatchinsertrequestresulttype/statusonly.md) — A value that indicates that the return type is a Boolean value representing whether the batch-insertion request succeeded.
- [`NSBatchInsertRequestResultType.objectIDs`](nsbatchinsertrequestresulttype/objectids.md) — A value that indicates the return type is an array of object IDs that corresponds to the inserted rows.
- [`NSBatchInsertRequestResultType.count`](nsbatchinsertrequestresulttype/count.md) — A value that indicates that the return type is the number of inserted rows.

### Initializers

- [`init(rawValue:)`](nsbatchinsertrequestresulttype/init(rawvalue_)~856649.md)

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

- [`result`](nsbatchinsertresult/result.md) — The result of a batch-insertion request.
- [`resultType`](nsbatchinsertresult/resulttype.md) — The type of result that Core Data returns from this request.
