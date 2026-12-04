---
title: "allowsCalendarPreview"
path: /documentation/eventkitui/ekeventviewcontroller/allowscalendarpreview
url: https://developer.apple.com/documentation/eventkitui/ekeventviewcontroller/allowscalendarpreview
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# allowsCalendarPreview

*Instance Property*

A Boolean that determines whether the user can preview the event in a calendar day.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var allowsCalendarPreview: Bool { get set }
```

## Discussion

If the event is an invitation and this property is [`true`](../../swift/true.md), then a table cell appears allowing the user to preview the event along with other events on the same day. If [`false`](../../swift/false.md) (the default), the calendar day preview does not appear. This property applies only to invitations.

## See Also

### Displaying and Editing Event Previews

- [`allowsEditing`](allowsediting.md) — A Boolean that determines whether the user may edit the event.
