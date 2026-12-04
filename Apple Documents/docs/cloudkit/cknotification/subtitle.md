---
title: "subtitle"
path: /documentation/cloudkit/cknotification/subtitle
url: https://developer.apple.com/documentation/cloudkit/cknotification/subtitle
kind: property
module: CloudKit
platforms: "iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.13+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)"
---

# subtitle

*Instance Property*

The notification’s subtitle.

**Availability:** iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.13+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)

```swift
var subtitle: String? { get }
```

## Discussion

The system ignores this property if [`subtitleLocalizationKey`](subtitlelocalizationkey.md) has a value.

## See Also

### Accessing the Notification Info

- [`alertBody`](alertbody.md) — The notification’s alert body. *(deprecated)*
- [`alertLocalizationKey`](alertlocalizationkey.md) — The key that identifies the localized text for the alert body. *(deprecated)*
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
- [`subtitleLocalizationKey`](subtitlelocalizationkey.md) — The key that identifies the localized string for the notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationArgs`](subtitlelocalizationargs.md) — The fields for building a notification’s subtitle. *(deprecated)*
