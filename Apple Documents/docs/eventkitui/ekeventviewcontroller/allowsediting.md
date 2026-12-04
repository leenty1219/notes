---
title: "allowsEditing"
path: /documentation/eventkitui/ekeventviewcontroller/allowsediting
url: https://developer.apple.com/documentation/eventkitui/ekeventviewcontroller/allowsediting
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# allowsEditing

*Instance Property*

A Boolean that determines whether the user may edit the event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var allowsEditing: Bool { get set }
```

## Discussion

If [`false`](../../swift/false.md) (the default), the event is not editable. If [`true`](../../swift/true.md), an Edit button appears, allowing the user to change properties of the event. This property applies only to events in calendars created by the user. For example, it doesn’t apply to invitations sent by another user.

## See Also

### Displaying and Editing Event Previews

- [`allowsCalendarPreview`](allowscalendarpreview.md) — A Boolean that determines whether the user can preview the event in a calendar day.
