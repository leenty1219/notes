---
title: "title"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class/title
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class/title
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+"
---

# title

*Instance Property*

The notification’s title.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+

```swift
var title: String? { get set }
```

## Discussion

CloudKit uses this value to set the `title` push notification property.

See [Generating a remote notification](../../../usernotifications/generating-a-remote-notification.md) for more detail about push notification properties.

## See Also

### Accessing the Notification Title

- [`titleLocalizationKey`](titlelocalizationkey.md) — The key that identifies the localized string for the notification’s title.
- [`titleLocalizationArgs`](titlelocalizationargs.md) — The fields for building a notification’s title.
