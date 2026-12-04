---
title: "EKEventStore"
path: /documentation/eventkit/ekeventstore
url: https://developer.apple.com/documentation/eventkit/ekeventstore
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKEventStore

*Class*

An object that accesses a person’s calendar events and reminders and supports the scheduling of new events.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKEventStore
```

## Mentioned in

- [Retrieving events and reminders](retrieving-events-and-reminders.md)
- [Accessing the event store](accessing-the-event-store.md)
- [Creating events and reminders](creating-events-and-reminders.md)

## Overview

The `EKEventStore` class is an app’s point of contact for accessing calendar and reminder data.

After initializing the event store, you must request access to events or reminders before attempting to fetch or create data. To request access to reminders, call [`requestFullAccessToReminders(completion:)`](ekeventstore/requestfullaccesstoreminders(completion_)~0d0b14.md). To request access to events, call [`requestWriteOnlyAccessToEvents(completion:)`](ekeventstore/requestwriteonlyaccesstoevents(completion_)~d65b46.md) or [`requestFullAccessToEvents(completion:)`](ekeventstore/requestfullaccesstoevents(completion_)~922554.md).

> **Important**
>
>  To request access to events and reminders, your app needs to include permission strings in its `Info.plist` file that explain to someone why the app needs access. For more information, see [Accessing the event store](accessing-the-event-store.md).

A typical workflow for using an event store is:

1. Create a predicate, or a search query for events, with [`predicateForEvents(withStart:end:calendars:)`](ekeventstore/predicateforevents(withstart_end_calendars_)~02a69f.md).
2. Fetch and process events that match the predicate with the [`events(matching:)`](ekeventstore/events(matching_)~63bd6a.md) and [`enumerateEvents(matching:using:)`](ekeventstore/enumerateevents(matching_using_)~baa586.md) methods.
3. Save and delete events from the event store with the [`save(_:span:commit:)`](ekeventstore/save(__span_commit_)~e5b697.md) and [`remove(_:span:commit:)`](ekeventstore/remove(__span_commit_)~5f15e4.md) methods.

Use similar methods to access and manipulate reminders.

After receiving an object from an event store, don’t use that object with a different event store. This restriction applies to [`EKObject`](ekobject.md) subclasses such as [`EKEvent`](ekevent.md), [`EKReminder`](ekreminder.md), [`EKCalendar`](ekcalendar.md), and [`EKSource`](eksource.md), as well as predicates that the event store creates. For example, don’t fetch an event from one event store, modify the event, and then pass it to [`save(_:span:)`](ekeventstore/save(__span_)~acad30.md) in a different store.

## Topics

### Creating event stores

- [`init()`](ekeventstore/init().md) — Creates a new event store.
- [`init(sources:)`](ekeventstore/init(sources_)~07fdf9.md) — Creates an event store that contains data for the specified sources.
- [`eventStoreIdentifier`](ekeventstore/eventstoreidentifier.md) — The unique identifier for the event store.

### Requesting access to events and reminders

- [`requestWriteOnlyAccessToEvents(completion:)`](ekeventstore/requestwriteonlyaccesstoevents(completion_)~d65b46.md) — Prompts the person using your app to grant or deny write access to event data.
- [`requestFullAccessToEvents(completion:)`](ekeventstore/requestfullaccesstoevents(completion_)~922554.md) — Prompts people to grant or deny read and write access to event data.
- [`requestFullAccessToReminders(completion:)`](ekeventstore/requestfullaccesstoreminders(completion_)~0d0b14.md) — Prompts people to grant or deny read and write access to reminders.
- [`authorizationStatus(for:)`](ekeventstore/authorizationstatus(for_)~3243b9.md) — Determines the authorization status for the given entity type.
- [`EKAuthorizationStatus`](ekauthorizationstatus.md) — The current authorization status for a specific entity type.
- [`EKEventStoreRequestAccessCompletionHandler`](ekeventstorerequestaccesscompletionhandler.md) — The signature for a closure that EventKit calls when requesting access to event and reminder data.
- [`NSCalendarsFullAccessUsageDescription`](../bundleresources/information-property-list/nscalendarsfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their calendar data.
- [`NSCalendarsWriteOnlyAccessUsageDescription`](../bundleresources/information-property-list/nscalendarswriteonlyaccessusagedescription.md) — A message that tells people why the app is requesting access to create calendar events.
- [`NSRemindersFullAccessUsageDescription`](../bundleresources/information-property-list/nsremindersfullaccessusagedescription.md) — A message that tells people why the app is requesting access to read and write their reminders data.

### Accessing account sources

- [`sources`](ekeventstore/sources.md) — An unordered array of objects that represent accounts that contain calendars.
- [`delegateSources`](ekeventstore/delegatesources.md) — The event sources delegated to the person using your app.
- [`source(withIdentifier:)`](ekeventstore/source(withidentifier_)~5f074e.md) — Locates an event source with the specified identifier.

### Saving and restoring state

- [`commit()`](ekeventstore/commit().md) — Commits all unsaved changes to the event store.
- [`reset()`](ekeventstore/reset().md) — Reverts the event store to its saved state.
- [`refreshSourcesIfNecessary()`](ekeventstore/refreshsourcesifnecessary().md) — Pulls new data from remote sources, if necessary.

### Accessing calendars

- [`defaultCalendarForNewEvents`](ekeventstore/defaultcalendarfornewevents.md) — The calendar that events are added to by default, as specified by user settings.
- [`defaultCalendarForNewReminders()`](ekeventstore/defaultcalendarfornewreminders().md) — Identifies the default calendar for adding reminders to, as specified by user settings.
- [`calendars(for:)`](ekeventstore/calendars(for_)~9c736f.md) — Identifies the calendars that support a given entity type, such as reminders or events.
- [`calendar(withIdentifier:)`](ekeventstore/calendar(withidentifier_)~a8e16e.md) — Locates a calendar with the specified identifier.
- [`saveCalendar(_:commit:)`](ekeventstore/savecalendar(__commit_)~7ba42d.md) — Saves a calendar to the event store by either committing or batching the changes.
- [`removeCalendar(_:commit:)`](ekeventstore/removecalendar(__commit_)~3e070d.md) — Removes a calendar from the event store by either committing or batching the changes.
- [`calendars`](ekeventstore/calendars.md) — The calendars associated with the event store. *(deprecated)*

### Accessing calendar events

- [`event(withIdentifier:)`](ekeventstore/event(withidentifier_)~8e1b36.md) — Locates the first occurrence of an event with a given identifier.
- [`calendarItem(withIdentifier:)`](ekeventstore/calendaritem(withidentifier_)~780f12.md) — Locates a reminder or the first occurrence of an event with the specified identifier.
- [`calendarItems(withExternalIdentifier:)`](ekeventstore/calendaritems(withexternalidentifier_)~987b8d.md) — Locates all reminders or the first occurrences of all events with the specified external identifier.
- [`remove(_:span:)`](ekeventstore/remove(__span_)~97931a.md) — Removes an event from the event store.
- [`remove(_:span:commit:)`](ekeventstore/remove(__span_commit_)~5f15e4.md) — Removes an event or recurring events from the event store by either committing or batching the changes.
- [`remove(_:commit:)`](ekeventstore/remove(__commit_)~944647.md) — Removes a reminder from the event store by either committing or batching the changes.
- [`save(_:span:)`](ekeventstore/save(__span_)~acad30.md) — Saves changes to an event permanently.
- [`save(_:span:commit:)`](ekeventstore/save(__span_commit_)~e5b697.md) — Saves an event or recurring events to the event store by either committing or batching the changes.
- [`save(_:commit:)`](ekeventstore/save(__commit_)~cec4a8.md) — Saves changes to a reminder by either committing or batching the changes.

### Searching calendars

- [`enumerateEvents(matching:using:)`](ekeventstore/enumerateevents(matching_using_)~baa586.md) — Finds all events that match a given predicate and calls a given callback for each event found.
- [`events(matching:)`](ekeventstore/events(matching_)~63bd6a.md) — Finds all events that match a given predicate.
- [`fetchReminders(matching:completion:)`](ekeventstore/fetchreminders(matching_completion_)~d65a47.md) — Fetches reminders that match a given predicate.
- [`cancelFetchRequest(_:)`](ekeventstore/cancelfetchrequest(__)~aa4a1c.md) — Cancels the request to fetch reminders.
- [`predicateForEvents(withStart:end:calendars:)`](ekeventstore/predicateforevents(withstart_end_calendars_)~02a69f.md) — Creates a predicate to identify events that occur within a given date range.
- [`predicateForReminders(in:)`](ekeventstore/predicateforreminders(in_)~0ae0e6.md) — Creates a predicate to identify all reminders in a collection of calendars.
- [`predicateForCompletedReminders(withCompletionDateStarting:ending:calendars:)`](ekeventstore/predicateforcompletedreminders(withcompletiondatestarting_ending_calendars_)~7aaed7.md) — Creates a predicate to identify all completed reminders that occur within a given date range.
- [`predicateForIncompleteReminders(withDueDateStarting:ending:calendars:)`](ekeventstore/predicateforincompletereminders(withduedatestarting_ending_calendars_)~297ab7.md) — Creates a predicate to identify all incomplete reminders that occur within a given date range.
- [`EKEventSearchCallback`](ekeventsearchcallback.md) — The signature for a closure that operates on events when enumerating them.

### Deprecated methods

- [`requestAccess(to:completion:)`](ekeventstore/requestaccess(to_completion_)~2c84c7.md) — Prompts the person using your app to grant or deny access to event or reminder data. *(deprecated)*

### Structures

- [`EKEventStore.EventStoreChanged`](ekeventstore/eventstorechanged.md) — A notification posted when changes are made to the Calendar or Reminders database.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Essentials

- [Accessing the event store](accessing-the-event-store.md) — Request access to a person’s calendar data through the event store.
- [Accessing Calendar using EventKit and EventKitUI](accessing-calendar-using-eventkit-and-eventkitui.md) — Choose and implement the appropriate Calendar access level in your app.
