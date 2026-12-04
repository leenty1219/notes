---
title: "EKError.Code"
path: /documentation/eventkit/ekerror/code
url: https://developer.apple.com/documentation/eventkit/ekerror/code
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKError.Code

*Enumeration*

Error codes for EventKit errors.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum Code
```

## Topics

### Constants

- [`EKError.Code.eventNotMutable`](code/eventnotmutable.md) — The event isn’t mutable and you can’t save or delete it.
- [`EKError.Code.noCalendar`](code/nocalendar.md) — The event isn’t associated with a calendar.
- [`EKError.Code.noStartDate`](code/nostartdate.md) — The event has no start date set.
- [`EKError.Code.noEndDate`](code/noenddate.md) — The event has no end date set.
- [`EKError.Code.datesInverted`](code/datesinverted.md) — The event’s end date occurs before its start date.
- [`EKError.Code.internalFailure`](code/internalfailure.md) — An internal error occurred.
- [`EKError.Code.calendarReadOnly`](code/calendarreadonly.md) — The calendar is read-only and you can’t add events to it.
- [`EKError.Code.durationGreaterThanRecurrence`](code/durationgreaterthanrecurrence.md) — The duration of an event is greater than its recurrence interval.
- [`EKError.Code.alarmGreaterThanRecurrence`](code/alarmgreaterthanrecurrence.md) — The alarm interval is greater than the recurrence interval.
- [`EKError.Code.startDateTooFarInFuture`](code/startdatetoofarinfuture.md) — The start date is further into the future than the calendar can display.
- [`EKError.Code.startDateCollidesWithOtherOccurrence`](code/startdatecollideswithotheroccurrence.md) — The event’s start date collides with another occurrence of the event.
- [`EKError.Code.objectBelongsToDifferentStore`](code/objectbelongstodifferentstore.md) — The object belongs to a different calendar store.
- [`EKError.Code.invitesCannotBeMoved`](code/invitescannotbemoved.md) — You can’t move the event because it’s an invitation.
- [`EKError.Code.invalidSpan`](code/invalidspan.md) — The system encountered an invalid span during a save or deletion.
- [`EKError.Code.calendarHasNoSource`](code/calendarhasnosource.md) — You can’t save the calendar without setting a source first.
- [`EKError.Code.calendarSourceCannotBeModified`](code/calendarsourcecannotbemodified.md) — You can’t move the calendar to another source.
- [`EKError.Code.calendarIsImmutable`](code/calendarisimmutable.md) — The calendar is immutable and you can’t modify or delete it.
- [`EKError.Code.sourceDoesNotAllowCalendarAddDelete`](code/sourcedoesnotallowcalendaradddelete.md) — The source doesn’t allow you to add or delete calendars.
- [`EKError.Code.recurringReminderRequiresDueDate`](code/recurringreminderrequiresduedate.md) — The recurring reminder requires a due date.
- [`EKError.Code.structuredLocationsNotSupported`](code/structuredlocationsnotsupported.md) — The source to which this calendar belongs doesn’t support structured locations.
- [`EKError.Code.reminderLocationsNotSupported`](code/reminderlocationsnotsupported.md) — The source doesn’t support locations on reminders.
- [`EKError.Code.alarmProximityNotSupported`](code/alarmproximitynotsupported.md) — The source doesn’t allow geofences on alarms.
- [`EKError.Code.calendarDoesNotAllowEvents`](code/calendardoesnotallowevents.md) — The calendar doesn’t allow you to add events.
- [`EKError.Code.calendarDoesNotAllowReminders`](code/calendardoesnotallowreminders.md) — The calendar doesn’t allow you to add reminders.
- [`EKError.Code.sourceDoesNotAllowReminders`](code/sourcedoesnotallowreminders.md) — The source doesn’t allow calendars supporting reminder entity types.
- [`EKError.Code.sourceDoesNotAllowEvents`](code/sourcedoesnotallowevents.md) — The source doesn’t allow calendars supporting event entity types.
- [`EKError.Code.priorityIsInvalid`](code/priorityisinvalid.md) — The priority number for the reminder is invalid.
- [`EKError.Code.invalidEntityType`](code/invalidentitytype.md) — The entity type is invalid.
- [`EKError.Code.procedureAlarmsNotMutable`](code/procedurealarmsnotmutable.md) — You can’t create or modify procedure alarms.
- [`EKError.Code.eventStoreNotAuthorized`](code/eventstorenotauthorized.md) — The user hasn’t authorized your app to access events or reminders.
- [`EKError.Code.osNotSupported`](code/osnotsupported.md) — The action isn’t supported on the current operating system.
- [`EKError.Code.invalidInviteReplyCalendar`](code/invalidinvitereplycalendar.md) — The calendar is invalid or nil.
- [`EKError.Code.notificationsCollectionFlagNotSet`](code/notificationscollectionflagnotset.md) — The notification collection doesn’t have the notifications collection flag.
- [`EKError.Code.sourceMismatch`](code/sourcemismatch.md) — The object’s source doesn’t match its container’s source.
- [`EKError.Code.notificationCollectionMismatch`](code/notificationcollectionmismatch.md) — The notification collection that contains this notification doesn’t match the collection the system is trying to save.
- [`EKError.Code.notificationSavedWithoutCollection`](code/notificationsavedwithoutcollection.md) — The notification can’t save because you haven’t added it to a notification collection and saved the collection first.
- [`EKError.Code.last`](code/last.md) — This error is for internal use.

### Enumeration Cases

- [`EKError.Code.reminderAlarmContainsEmailOrUrl`](code/reminderalarmcontainsemailorurl.md)

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`EKError`](../ekerror.md) — An EventKit error.
- [`EKErrorDomain`](../ekerrordomain.md) — A string that identifies the EventKit error domain.
