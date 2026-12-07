---
title: "alert"
path: /documentation/accessoryliveactivities/accessoryliveactivity/content-swift.struct/alert
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryliveactivity/content-swift.struct/alert
kind: property
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# alert

*Instance Property*

The Live Activity update’s alert message.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
let alert: AccessoryLiveActivity.Content.AlertMessage?
```

## Discussion

The `alert` property is `nil` if the Live Activity update doesn’t require displaying an alert on your accessory.

## See Also

### Alerting people

- [`AccessoryLiveActivity.Content.AlertMessage`](alertmessage.md) — The content you use as an alert for a Live Activity update on your accessory.
