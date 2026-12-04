---
title: "delegate"
path: /documentation/eventkitui/ekcalendarchooser/delegate
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooser/delegate
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

The calendar chooser’s delegate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
weak var delegate: (any EKCalendarChooserDelegate)? { get set }
```

## Discussion

This object should conform to [`EKCalendarChooserDelegate`](../ekcalendarchooserdelegate.md).

## See Also

### Managing Calendar Selection

- [`EKCalendarChooserDelegate`](../ekcalendarchooserdelegate.md) — Methods a calendar chooser’s delegate may use to receive notifications.
