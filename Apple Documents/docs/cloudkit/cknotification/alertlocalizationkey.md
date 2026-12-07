---
title: "alertLocalizationKey"
path: /documentation/cloudkit/cknotification/alertlocalizationkey
url: https://developer.apple.com/documentation/cloudkit/cknotification/alertlocalizationkey
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.10+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# alertLocalizationKey

*Instance Property*

The key that identifies the localized text for the alert body.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.10+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
var alertLocalizationKey: String? { get }
```

## Discussion

When the system delivers a push notification to your app, it gets the text for the alert body by looking up the specified key in your app’s `Localizable.strings` file. CloudKit ignores the value in [`alertBody`](alertbody.md) if you set this property.

## See Also

### Accessing the Notification Info

- [`alertBody`](alertbody.md) — The notification’s alert body. *(deprecated)*
- [`alertLocalizationArgs`](alertlocalizationargs.md) — The fields for building a notification’s alert. *(deprecated)*
- [`alertActionLocalizationKey`](alertactionlocalizationkey.md) — The key that identifies the localized string for the notification’s action. *(deprecated)*
- [`alertLaunchImage`](alertlaunchimage.md) — The filename of an image to use as a launch image. *(deprecated)*
- [`soundName`](soundname.md) — The name of the sound file to play when a notification arrives. *(deprecated)*
- [`badge`](badge.md) — The value that the app icon’s badge displays. *(deprecated)*
- [`category`](category.md) — The name of the action group that corresponds to this notification. *(deprecated)*
- [`subscriptionID`](subscriptionid-16ygj.md) — The ID of the subscription that triggers the notification.
- [`subscriptionOwnerUserRecordID`](subscriptionowneruserrecordid.md) — The ID of the user record that creates the subscription that generates the push notification.
- [`title`](title.md) — The notification’s title. *(deprecated)*
- [`titleLocalizationKey`](titlelocalizationkey.md) — The key that identifies the localized string for the notification’s title. *(deprecated)*
- [`titleLocalizationArgs`](titlelocalizationargs.md) — The fields for building a notification’s title. *(deprecated)*
- [`subtitle`](subtitle.md) — The notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationKey`](subtitlelocalizationkey.md) — The key that identifies the localized string for the notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationArgs`](subtitlelocalizationargs.md) — The fields for building a notification’s subtitle. *(deprecated)*
