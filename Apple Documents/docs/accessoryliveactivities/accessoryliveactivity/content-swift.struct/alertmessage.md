---
title: "AccessoryLiveActivity.Content.AlertMessage"
path: /documentation/accessoryliveactivities/accessoryliveactivity/content-swift.struct/alertmessage
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryliveactivity/content-swift.struct/alertmessage
kind: struct
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# AccessoryLiveActivity.Content.AlertMessage

*Structure*

The content you use as an alert for a Live Activity update on your accessory.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
struct AlertMessage
```

## Overview

Use the message’s [`title`](alertmessage/title.md) and [`body`](alertmessage/body.md) properties to create a notification-style alert on your accessory.

## Topics

### Accessing alert text

- [`title`](alertmessage/title.md) — The title of the alert.
- [`body`](alertmessage/body.md) — The body text of the alert.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Alerting people

- [`alert`](alert.md) — The Live Activity update’s alert message.
