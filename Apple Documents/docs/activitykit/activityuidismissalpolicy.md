---
title: "ActivityUIDismissalPolicy"
path: /documentation/activitykit/activityuidismissalpolicy
url: https://developer.apple.com/documentation/activitykit/activityuidismissalpolicy
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# ActivityUIDismissalPolicy

*Structure*

The structure that describes when the system should remove a Live Activity that ended.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct ActivityUIDismissalPolicy
```

## Topics

### Dismissing a Live Activity

- [`default`](activityuidismissalpolicy/default.md) — The system’s default dismissal policy for the Live Activity.
- [`immediate`](activityuidismissalpolicy/immediate.md) — The system immediately removes the Live Activity that ended.
- [`after(_:)`](activityuidismissalpolicy/after(__)~08da1f.md) — The system removes the Live Activity that ended at the specified time within a four-hour window.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Ending a Live Activity

- [`end(_:dismissalPolicy:)`](activity/end(__dismissalpolicy_)~b750b4.md) — Ends an active Live Activity.
- [`end(_:dismissalPolicy:timestamp:)`](activity/end(__dismissalpolicy_timestamp_)~70c195.md) — Ends an active Live Activity.
