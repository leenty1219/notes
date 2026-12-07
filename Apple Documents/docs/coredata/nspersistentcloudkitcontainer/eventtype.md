---
title: "NSPersistentCloudKitContainer.EventType"
path: /documentation/coredata/nspersistentcloudkitcontainer/eventtype
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/eventtype
kind: enum
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSPersistentCloudKitContainer.EventType

*Enumeration*

The type of event in a persistent CloudKit container, either setup, import, or export.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum EventType
```

## Topics

### Event Types

- [`NSPersistentCloudKitContainer.EventType.setup`](eventtype/setup.md) — An event the persistent CloudKit container generates when setting up a store.
- [`NSPersistentCloudKitContainer.EventType.import`](eventtype/import.md) — An event the persistent CloudKit container generates when importing records into a store.
- [`NSPersistentCloudKitContainer.EventType.export`](eventtype/export.md) — An event the persistent CloudKit container generates when exporting managed objects from a store.

### Initializers

- [`init(rawValue:)`](eventtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring Container Events

- [`NSPersistentCloudKitContainer.Event`](event.md) — An object that represents activity in a persistent CloudKit container.
- [`NSPersistentCloudKitContainerEventRequest`](../nspersistentcloudkitcontainereventrequest.md) — A request to fetch setup, import, or export events in a persistent CloudKit container.
- [`NSPersistentCloudKitContainerEventResult`](../nspersistentcloudkitcontainereventresult.md) — The result of a request to fetch persistent CloudKit container events.
- [`eventChangedNotification`](eventchangednotification.md) — A notification that contains details about an event in a persistent CloudKit container.
- [`eventNotificationUserInfoKey`](eventnotificationuserinfokey.md) — The user info dictionary key for the persistent CloudKit container event.
