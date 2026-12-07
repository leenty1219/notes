---
title: "NSPersistentCloudKitContainerEventRequest"
path: /documentation/coredata/nspersistentcloudkitcontainereventrequest
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainereventrequest
kind: class
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSPersistentCloudKitContainerEventRequest

*Class*

A request to fetch setup, import, or export events in a persistent CloudKit container.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
class NSPersistentCloudKitContainerEventRequest
```

## Topics

### Fetching Events

- [`fetchEvents(after:)`](nspersistentcloudkitcontainereventrequest/fetchevents(after_)-5izg7~0fc8a9.md) — Creates a fetch request for events after a specified date from a persistent CloudKit container.
- [`fetchEvents(after:)`](nspersistentcloudkitcontainereventrequest/fetchevents(after_)-3yfp~f72ec0.md) — Creates a fetch request for events that occur after a specified event from a persistent CloudKit container.
- [`fetchEvents(matchingFetch:)`](nspersistentcloudkitcontainereventrequest/fetchevents(matchingfetch_)~1d6363.md) — Creates a fetch request for events that match a specified fetch request from a persistent CloudKit container.
- [`fetchForEvents()`](nspersistentcloudkitcontainereventrequest/fetchforevents().md) — Creates a fetch request for all events in a persistent CloudKit container.
- [`resultType`](nspersistentcloudkitcontainereventrequest/resulttype.md) — The type of result that the request returns.

## Relationships

### Inherits From

- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Monitoring Container Events

- [`NSPersistentCloudKitContainer.Event`](nspersistentcloudkitcontainer/event.md) — An object that represents activity in a persistent CloudKit container.
- [`NSPersistentCloudKitContainer.EventType`](nspersistentcloudkitcontainer/eventtype.md) — The type of event in a persistent CloudKit container, either setup, import, or export.
- [`NSPersistentCloudKitContainerEventResult`](nspersistentcloudkitcontainereventresult.md) — The result of a request to fetch persistent CloudKit container events.
- [`eventChangedNotification`](nspersistentcloudkitcontainer/eventchangednotification.md) — A notification that contains details about an event in a persistent CloudKit container.
- [`eventNotificationUserInfoKey`](nspersistentcloudkitcontainer/eventnotificationuserinfokey.md) — The user info dictionary key for the persistent CloudKit container event.
