---
title: "editViewDelegate"
path: /documentation/eventkitui/ekeventeditviewcontroller/editviewdelegate
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewcontroller/editviewdelegate
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# editViewDelegate

*Instance Property*

The delegate to notify when editing an event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
weak var editViewDelegate: (any EKEventEditViewDelegate)? { get set }
```

## See Also

### Managing the Event Editing Interface

- [`EKEventEditViewDelegate`](../ekeventeditviewdelegate.md) — A notification sent to the delegate when the user finishes editing an event.
