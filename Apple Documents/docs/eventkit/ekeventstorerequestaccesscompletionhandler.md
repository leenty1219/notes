---
title: "EKEventStoreRequestAccessCompletionHandler"
path: /documentation/eventkit/ekeventstorerequestaccesscompletionhandler
url: https://developer.apple.com/documentation/eventkit/ekeventstorerequestaccesscompletionhandler
kind: typealias
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKEventStoreRequestAccessCompletionHandler

*Type Alias*

The signature for a closure that EventKit calls when requesting access to event and reminder data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
typealias EKEventStoreRequestAccessCompletionHandler = (Bool, (any Error)?) -> Void
```

## Parameters

- `granted`: [`true`](../swift/true.md) if the user allows the app to access data in the event store; otherwise, [`false`](../swift/false.md).
- `error`: The error that occurred, if any; otherwise, `nil`.

## See Also

### Requesting access to events and reminders

- [`requestWriteOnlyAccessToEvents(completion:)`](ekeventstore/requestwriteonlyaccesstoevents(completion_)~d65b46.md) — Prompts the person using your app to grant or deny write access to event data.
- [`requestFullAccessToEvents(completion:)`](ekeventstore/requestfullaccesstoevents(completion_)~922554.md) — Prompts people to grant or deny read and write access to event data.
- [`requestFullAccessToReminders(completion:)`](ekeventstore/requestfullaccesstoreminders(completion_)~0d0b14.md) — Prompts people to grant or deny read and write access to reminders.
- [`authorizationStatus(for:)`](ekeventstore/authorizationstatus(for_)~3243b9.md) — Determines the authorization status for the given entity type.
- [`EKAuthorizationStatus`](ekauthorizationstatus.md) — The current authorization status for a specific entity type.
- [`NSCalendarsFullAccessUsageDescription`](../bundleresources/information-property-list/nscalendarsfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their calendar data.
- [`NSCalendarsWriteOnlyAccessUsageDescription`](../bundleresources/information-property-list/nscalendarswriteonlyaccessusagedescription.md) — A message that tells people why the app is requesting access to create calendar events.
- [`NSRemindersFullAccessUsageDescription`](../bundleresources/information-property-list/nsremindersfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their reminders data.
