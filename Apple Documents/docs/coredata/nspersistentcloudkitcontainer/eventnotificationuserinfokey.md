---
title: "eventNotificationUserInfoKey"
path: /documentation/coredata/nspersistentcloudkitcontainer/eventnotificationuserinfokey
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/eventnotificationuserinfokey
kind: property
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# eventNotificationUserInfoKey

*Type Property*

The user info dictionary key for the persistent CloudKit container event.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
class let eventNotificationUserInfoKey: String
```

## See Also

### Monitoring Container Events

- [`NSPersistentCloudKitContainer.Event`](event.md) — An object that represents activity in a persistent CloudKit container.
- [`NSPersistentCloudKitContainer.EventType`](eventtype.md) — The type of event in a persistent CloudKit container, either setup, import, or export.
- [`NSPersistentCloudKitContainerEventRequest`](../nspersistentcloudkitcontainereventrequest.md) — A request to fetch setup, import, or export events in a persistent CloudKit container.
- [`NSPersistentCloudKitContainerEventResult`](../nspersistentcloudkitcontainereventresult.md) — The result of a request to fetch persistent CloudKit container events.
- [`eventChangedNotification`](eventchangednotification.md) — A notification that contains details about an event in a persistent CloudKit container.
