---
title: "EKAuthorizationStatus"
path: /documentation/eventkit/ekauthorizationstatus
url: https://developer.apple.com/documentation/eventkit/ekauthorizationstatus
kind: enum
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+"
---

# EKAuthorizationStatus

*Enumeration*

The current authorization status for a specific entity type.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+

```swift
enum EKAuthorizationStatus
```

## Topics

### Status

- [`EKAuthorizationStatus.fullAccess`](ekauthorizationstatus/fullaccess.md) — The app has both read and write access to the requested entity type.
- [`EKAuthorizationStatus.writeOnly`](ekauthorizationstatus/writeonly.md) — The app has write-only access to the requested entity type.
- [`EKAuthorizationStatus.denied`](ekauthorizationstatus/denied.md) — The person explicitly denied access to the service for the app.
- [`EKAuthorizationStatus.notDetermined`](ekauthorizationstatus/notdetermined.md) — The person hasn’t chosen whether the app may access the service.
- [`EKAuthorizationStatus.restricted`](ekauthorizationstatus/restricted.md) — The app isn’t authorized to access the service.

### Deprecated values

- [`authorized`](ekauthorizationstatus/authorized.md) — The app can access the service. *(deprecated)*

### Initializers

- [`init(rawValue:)`](ekauthorizationstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requesting access to events and reminders

- [`requestWriteOnlyAccessToEvents(completion:)`](ekeventstore/requestwriteonlyaccesstoevents(completion_)~d65b46.md) — Prompts the person using your app to grant or deny write access to event data.
- [`requestFullAccessToEvents(completion:)`](ekeventstore/requestfullaccesstoevents(completion_)~922554.md) — Prompts people to grant or deny read and write access to event data.
- [`requestFullAccessToReminders(completion:)`](ekeventstore/requestfullaccesstoreminders(completion_)~0d0b14.md) — Prompts people to grant or deny read and write access to reminders.
- [`authorizationStatus(for:)`](ekeventstore/authorizationstatus(for_)~3243b9.md) — Determines the authorization status for the given entity type.
- [`EKEventStoreRequestAccessCompletionHandler`](ekeventstorerequestaccesscompletionhandler.md) — The signature for a closure that EventKit calls when requesting access to event and reminder data.
- [`NSCalendarsFullAccessUsageDescription`](../bundleresources/information-property-list/nscalendarsfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their calendar data.
- [`NSCalendarsWriteOnlyAccessUsageDescription`](../bundleresources/information-property-list/nscalendarswriteonlyaccessusagedescription.md) — A message that tells people why the app is requesting access to create calendar events.
- [`NSRemindersFullAccessUsageDescription`](../bundleresources/information-property-list/nsremindersfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their reminders data.
