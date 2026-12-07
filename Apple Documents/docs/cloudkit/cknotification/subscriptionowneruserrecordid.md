---
title: "subscriptionOwnerUserRecordID"
path: /documentation/cloudkit/cknotification/subscriptionowneruserrecordid
url: https://developer.apple.com/documentation/cloudkit/cknotification/subscriptionowneruserrecordid
kind: property
module: CloudKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# subscriptionOwnerUserRecordID

*Instance Property*

The ID of the user record that creates the subscription that generates the push notification.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@NSCopying var subscriptionOwnerUserRecordID: CKRecord.ID? { get }
```

## Discussion

On a system that supports multiple users, such as tvOS, use this identifier to check whether the pending content is for the current user. If your app always fetches data from CloudKit on launch, you may improve efficiency by disregarding notifications for other users.

For more information about supporting a multiuser environment, see [Personalizing Your App for Each User on Apple TV](../../tvservices/personalizing-your-app-for-each-user-on-apple-tv.md).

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
- [`title`](title.md) — The notification’s title. *(deprecated)*
- [`titleLocalizationKey`](titlelocalizationkey.md) — The key that identifies the localized string for the notification’s title. *(deprecated)*
- [`titleLocalizationArgs`](titlelocalizationargs.md) — The fields for building a notification’s title. *(deprecated)*
- [`subtitle`](subtitle.md) — The notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationKey`](subtitlelocalizationkey.md) — The key that identifies the localized string for the notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationArgs`](subtitlelocalizationargs.md) — The fields for building a notification’s subtitle. *(deprecated)*
