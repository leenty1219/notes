---
title: "subtitleLocalizationKey"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class/subtitlelocalizationkey
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class/subtitlelocalizationkey
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+"
---

# subtitleLocalizationKey

*Instance Property*

The key that identifies the localized string for the notification’s subtitle.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+

```swift
var subtitleLocalizationKey: String? { get set }
```

## Discussion

CloudKit uses this value to set the `subtitle-loc-key` push notification property. Setting this property overrides any value in [`subtitle`](subtitle.md).

See [Generating a remote notification](../../../usernotifications/generating-a-remote-notification.md) for more details about push notification properties.

## See Also

### Accessing the Notification Subtitle

- [`subtitle`](subtitle.md) — The notification’s subtitle.
- [`subtitleLocalizationArgs`](subtitlelocalizationargs.md) — The fields for building a notification’s subtitle.
