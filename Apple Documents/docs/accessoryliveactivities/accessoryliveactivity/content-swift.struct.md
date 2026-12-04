---
title: "AccessoryLiveActivity.Content"
path: /documentation/accessoryliveactivities/accessoryliveactivity/content-swift.struct
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryliveactivity/content-swift.struct
kind: struct
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# AccessoryLiveActivity.Content

*Structure*

The content of an alert for a forwarded Live Activity.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
struct Content
```

## Topics

### Alerting people

- [`alert`](content-swift.struct/alert.md) — The Live Activity update’s alert message.
- [`AccessoryLiveActivity.Content.AlertMessage`](content-swift.struct/alertmessage.md) — The content you use as an alert for a Live Activity update on your accessory.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the activity’s state and content

- [`state`](state.md) — The current state of the activity in its life cycle.
- [`content`](content-swift.property.md) — The updated content of the forwarded Live Activity.
