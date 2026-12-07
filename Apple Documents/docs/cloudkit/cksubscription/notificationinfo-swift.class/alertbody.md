---
title: "alertBody"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class/alertbody
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class/alertbody
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# alertBody

*Instance Property*

The text for the notification’s alert.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
var alertBody: String? { get set }
```

## Discussion

Set this property’s value to have the system display the specified string when it receives the corresponding push notification. If you localize your app’s content, use the [`alertLocalizationKey`](alertlocalizationkey.md) property instead.

## See Also

### Accessing the Notification Alert

- [`alertLocalizationKey`](alertlocalizationkey.md) — The key that identifies the localized string for the notification’s alert.
- [`alertLocalizationArgs`](alertlocalizationargs.md) — The fields for building a notification’s alert.
- [`alertActionLocalizationKey`](alertactionlocalizationkey.md) — The key that identifies the localized string for the notification’s action.
- [`alertLaunchImage`](alertlaunchimage.md) — The filename of an image to use as a launch image.
- [`soundName`](soundname.md) — The filename of the sound file to play when a notification arrives.
