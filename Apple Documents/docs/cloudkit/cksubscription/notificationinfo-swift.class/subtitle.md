---
title: "subtitle"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class/subtitle
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class/subtitle
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+"
---

# subtitle

*Instance Property*

The notification’s subtitle.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+

```swift
var subtitle: String? { get set }
```

## Discussion

CloudKit uses this value to set the `subtitle` push notification property. If you set [`subtitleLocalizationKey`](subtitlelocalizationkey.md), CloudKit ignores this value.

See [Generating a remote notification](../../../usernotifications/generating-a-remote-notification.md) for more details about push notification properties.

## See Also

### Accessing the Notification Subtitle

- [`subtitleLocalizationKey`](subtitlelocalizationkey.md) — The key that identifies the localized string for the notification’s subtitle.
- [`subtitleLocalizationArgs`](subtitlelocalizationargs.md) — The fields for building a notification’s subtitle.
