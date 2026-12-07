---
title: "init(selectionStyle:displayStyle:eventStore:)"
path: /documentation/eventkitui/ekcalendarchooser/init(selectionstyle:displaystyle:eventstore:)
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooser/init(selectionstyle:displaystyle:eventstore:)
kind: init
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# init(selectionStyle:displayStyle:eventStore:)

*Initializer*

Initializes a newly created calendar chooser.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
init(selectionStyle: EKCalendarChooserSelectionStyle, displayStyle: EKCalendarChooserDisplayStyle, eventStore: EKEventStore)
```

## Parameters

- `selectionStyle`: Determines whether to allow selection of multiple calendars. Possible values are described in [`EKCalendarChooserSelectionStyle`](../ekcalendarchooserselectionstyle.md).
- `displayStyle`: Determines which calendars to display. Possible values are described in [`EKCalendarChooserDisplayStyle`](../ekcalendarchooserdisplaystyle.md).
- `eventStore`: The event store to which the calendars belong.

## Return Value

The initialized calendar chooser.

## See Also

### Initializing Calendar Choosers

- [`init(selectionStyle:displayStyle:entityType:eventStore:)`](init(selectionstyle_displaystyle_entitytype_eventstore_)~75ab9b.md) — Initializes a newly created calendar chooser for a specific entity type.
