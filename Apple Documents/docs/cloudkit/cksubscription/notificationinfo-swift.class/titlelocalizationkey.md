---
title: "titleLocalizationKey"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class/titlelocalizationkey
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class/titlelocalizationkey
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+"
---

# titleLocalizationKey

*Instance Property*

The key that identifies the localized string for the notification’s title.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+

```swift
var titleLocalizationKey: String? { get set }
```

## Discussion

CloudKit uses this value to set the `title-loc-key` push notification property.

See [Generating a remote notification](../../../usernotifications/generating-a-remote-notification.md) for more details about push notification properties.

## See Also

### Accessing the Notification Title

- [`title`](title.md) — The notification’s title.
- [`titleLocalizationArgs`](titlelocalizationargs.md) — The fields for building a notification’s title.
