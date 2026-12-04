---
title: "alertLaunchImage"
path: /documentation/cloudkit/cksubscription/notificationinfo-swift.class/alertlaunchimage
url: https://developer.apple.com/documentation/cloudkit/cksubscription/notificationinfo-swift.class/alertlaunchimage
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# alertLaunchImage

*Instance Property*

The filename of an image to use as a launch image.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
var alertLaunchImage: String? { get set }
```

## Discussion

If you specify a value, the system uses it to locate an image in the app’s bundle, and displays it as a launch image when the user launches the app after receiving a push notification.

## See Also

### Accessing the Notification Alert

- [`alertBody`](alertbody.md) — The text for the notification’s alert.
- [`alertLocalizationKey`](alertlocalizationkey.md) — The key that identifies the localized string for the notification’s alert.
- [`alertLocalizationArgs`](alertlocalizationargs.md) — The fields for building a notification’s alert.
- [`alertActionLocalizationKey`](alertactionlocalizationkey.md) — The key that identifies the localized string for the notification’s action.
- [`soundName`](soundname.md) — The filename of the sound file to play when a notification arrives.
