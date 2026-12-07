---
title: "NSPersistentCloudKitContainer.Event"
path: /documentation/coredata/nspersistentcloudkitcontainer/event
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/event
kind: class
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSPersistentCloudKitContainer.Event

*Class*

An object that represents activity in a persistent CloudKit container.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
class Event
```

## Topics

### Inspecting Event Properties

- [`type`](event/type.md) — The type of event, either setup, import, or export.
- [`identifier`](event/identifier.md) — A unique identifier for the event in a container.
- [`storeIdentifier`](event/storeidentifier.md) — The associated store identifier in the container for the event.
- [`succeeded`](event/succeeded.md) — A Boolean value that indicates whether the operation the event represents is successful.
- [`startDate`](event/startdate.md) — The start date of the operation that the event represents.
- [`endDate`](event/enddate.md) — The end date of the operation that the event represents.
- [`error`](event/error.md) — An error that indicates why an operation fails.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring Container Events

- [`NSPersistentCloudKitContainer.EventType`](eventtype.md) — The type of event in a persistent CloudKit container, either setup, import, or export.
- [`NSPersistentCloudKitContainerEventRequest`](../nspersistentcloudkitcontainereventrequest.md) — A request to fetch setup, import, or export events in a persistent CloudKit container.
- [`NSPersistentCloudKitContainerEventResult`](../nspersistentcloudkitcontainereventresult.md) — The result of a request to fetch persistent CloudKit container events.
- [`eventChangedNotification`](eventchangednotification.md) — A notification that contains details about an event in a persistent CloudKit container.
- [`eventNotificationUserInfoKey`](eventnotificationuserinfokey.md) — The user info dictionary key for the persistent CloudKit container event.
