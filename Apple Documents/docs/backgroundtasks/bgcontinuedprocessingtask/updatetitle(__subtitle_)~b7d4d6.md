---
title: "updateTitle(_:subtitle:)"
path: /documentation/backgroundtasks/bgcontinuedprocessingtask/updatetitle(_:subtitle:)
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtask/updatetitle(_:subtitle:)
kind: method
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# updateTitle(_:subtitle:)

*Instance Method*

Update the task title and subtitle that the system displays to a person.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
func updateTitle(_ title: String, subtitle: String)
```

## Parameters

- `title`: The localized title displayed to a person.
- `subtitle`: The localized subtitle displayed to a person.

## Discussion

The system displays Continuous Background Task requests in a Live Activity for a person to monitor progress and cancel a task, if they wish.

## See Also

### Titling the task

- [`title`](title.md) — The localized title displayed to a person.
- [`subtitle`](subtitle.md) — The localized subtitle displayed to a person.
