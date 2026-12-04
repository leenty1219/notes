---
title: "init(selectionStyle:displayStyle:entityType:eventStore:)"
path: /documentation/eventkitui/ekcalendarchooser/init(selectionstyle:displaystyle:entitytype:eventstore:)
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooser/init(selectionstyle:displaystyle:entitytype:eventstore:)
kind: init
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# init(selectionStyle:displayStyle:entityType:eventStore:)

*Initializer*

Initializes a newly created calendar chooser for a specific entity type.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
init(selectionStyle style: EKCalendarChooserSelectionStyle, displayStyle: EKCalendarChooserDisplayStyle, entityType: EKEntityType, eventStore: EKEventStore)
```

## Parameters

- `style`: Determines whether to allow selection of multiple calendars. Possible values are described in [`EKCalendarChooserSelectionStyle`](../ekcalendarchooserselectionstyle.md).
- `displayStyle`: Determines which calendars to display. Possible values are described in [`EKCalendarChooserDisplayStyle`](../ekcalendarchooserdisplaystyle.md).
- `entityType`: The entity type of the calendar. Possible values are [`EKEntityType.event`](../../eventkit/ekentitytype/event.md) and [`EKEntityType.reminder`](../../eventkit/ekentitytype/reminder.md).
- `eventStore`: The event store to which the calendars belong.

## Return Value

The initialized calendar chooser.

## See Also

### Initializing Calendar Choosers

- [`init(selectionStyle:displayStyle:eventStore:)`](init(selectionstyle_displaystyle_eventstore_)~f812a9.md) — Initializes a newly created calendar chooser.
