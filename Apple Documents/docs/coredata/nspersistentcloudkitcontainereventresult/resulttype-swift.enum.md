---
title: "NSPersistentCloudKitContainerEventResult.ResultType"
path: /documentation/coredata/nspersistentcloudkitcontainereventresult/resulttype-swift.enum
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainereventresult/resulttype-swift.enum
kind: enum
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSPersistentCloudKitContainerEventResult.ResultType

*Enumeration*

The types of results from a persistent CloudKit container event fetch request.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum ResultType
```

## Topics

### Result Types

- [`NSPersistentCloudKitContainerEventResult.ResultType.events`](resulttype-swift.enum/events.md) — The persistent CloudKit container events that match the event request.
- [`NSPersistentCloudKitContainerEventResult.ResultType.countEvents`](resulttype-swift.enum/countevents.md) — The number of CloudKit container events that match the event request.

### Initializers

- [`init(rawValue:)`](resulttype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling Event Results

- [`result`](result.md) — The result of the persistent CloudKit container event request, which the result type determines.
- [`resultType`](resulttype-swift.property.md) — The type of result that the CloudKit container event fetch request returns.
