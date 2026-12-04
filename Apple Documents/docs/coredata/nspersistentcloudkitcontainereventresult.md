---
title: "NSPersistentCloudKitContainerEventResult"
path: /documentation/coredata/nspersistentcloudkitcontainereventresult
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainereventresult
kind: class
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSPersistentCloudKitContainerEventResult

*Class*

The result of a request to fetch persistent CloudKit container events.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
class NSPersistentCloudKitContainerEventResult
```

## Topics

### Handling Event Results

- [`result`](nspersistentcloudkitcontainereventresult/result.md) — The result of the persistent CloudKit container event request, which the result type determines.
- [`resultType`](nspersistentcloudkitcontainereventresult/resulttype-swift.property.md) — The type of result that the CloudKit container event fetch request returns.
- [`NSPersistentCloudKitContainerEventResult.ResultType`](nspersistentcloudkitcontainereventresult/resulttype-swift.enum.md) — The types of results from a persistent CloudKit container event fetch request.

## Relationships

### Inherits From

- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Monitoring Container Events

- [`NSPersistentCloudKitContainer.Event`](nspersistentcloudkitcontainer/event.md) — An object that represents activity in a persistent CloudKit container.
- [`NSPersistentCloudKitContainer.EventType`](nspersistentcloudkitcontainer/eventtype.md) — The type of event in a persistent CloudKit container, either setup, import, or export.
- [`NSPersistentCloudKitContainerEventRequest`](nspersistentcloudkitcontainereventrequest.md) — A request to fetch setup, import, or export events in a persistent CloudKit container.
- [`eventChangedNotification`](nspersistentcloudkitcontainer/eventchangednotification.md) — A notification that contains details about an event in a persistent CloudKit container.
- [`eventNotificationUserInfoKey`](nspersistentcloudkitcontainer/eventnotificationuserinfokey.md) — The user info dictionary key for the persistent CloudKit container event.
