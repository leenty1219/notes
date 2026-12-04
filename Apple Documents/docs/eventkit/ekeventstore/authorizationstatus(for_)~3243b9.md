---
title: "authorizationStatus(for:)"
path: /documentation/eventkit/ekeventstore/authorizationstatus(for:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/authorizationstatus(for:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+"
---

# authorizationStatus(for:)

*Type Method*

Determines the authorization status for the given entity type.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+

```swift
class func authorizationStatus(for entityType: EKEntityType) -> EKAuthorizationStatus
```

## Parameters

- `entityType`: The event or reminder entity type.

## Return Value

The app’s authorization status of the given type.

## See Also

### Requesting access to events and reminders

- [`requestWriteOnlyAccessToEvents(completion:)`](requestwriteonlyaccesstoevents(completion_)~d65b46.md) — Prompts the person using your app to grant or deny write access to event data.
- [`requestFullAccessToEvents(completion:)`](requestfullaccesstoevents(completion_)~922554.md) — Prompts people to grant or deny read and write access to event data.
- [`requestFullAccessToReminders(completion:)`](requestfullaccesstoreminders(completion_)~0d0b14.md) — Prompts people to grant or deny read and write access to reminders.
- [`EKAuthorizationStatus`](../ekauthorizationstatus.md) — The current authorization status for a specific entity type.
- [`EKEventStoreRequestAccessCompletionHandler`](../ekeventstorerequestaccesscompletionhandler.md) — The signature for a closure that EventKit calls when requesting access to event and reminder data.
- [`NSCalendarsFullAccessUsageDescription`](../../bundleresources/information-property-list/nscalendarsfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their calendar data.
- [`NSCalendarsWriteOnlyAccessUsageDescription`](../../bundleresources/information-property-list/nscalendarswriteonlyaccessusagedescription.md) — A message that tells people why the app is requesting access to create calendar events.
- [`NSRemindersFullAccessUsageDescription`](../../bundleresources/information-property-list/nsremindersfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their reminders data.
