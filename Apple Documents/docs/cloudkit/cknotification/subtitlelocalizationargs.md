---
title: "subtitleLocalizationArgs"
path: /documentation/cloudkit/cknotification/subtitlelocalizationargs
url: https://developer.apple.com/documentation/cloudkit/cknotification/subtitlelocalizationargs
kind: property
module: CloudKit
platforms: "iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.13+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)"
---

# subtitleLocalizationArgs

*Instance Property*

The fields for building a notification’s subtitle.

**Availability:** iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.13+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 4.0+ (deprecated 10.0)

```swift
var subtitleLocalizationArgs: [String]? { get }
```

## Discussion

This property is an array of field names that CloudKit uses to extract the corresponding values from the record that triggers the push notification. The values are strings, numbers, or dates. CloudKit may truncate strings with a length greater than 100 characters when it adds them to a notification’s payload.

If you use `%@` for your substitution variables, CloudKit replaces those variables by traversing the array in order. If you use variables of the form `%n$@`, where `n` is an integer, `n` represents the index (starting at 1) of the item in the array to use. So, the first item in the array replaces the variable `%1$@`, the second item replaces the variable `%2$@`, and so on. You can use indexed substitution variables to change the order of items in the resulting string, which might be necessary when you localize your app’s content.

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
- [`subtitle`](subtitle.md) — The notification’s subtitle. *(deprecated)*
- [`subtitleLocalizationKey`](subtitlelocalizationkey.md) — The key that identifies the localized string for the notification’s subtitle. *(deprecated)*
