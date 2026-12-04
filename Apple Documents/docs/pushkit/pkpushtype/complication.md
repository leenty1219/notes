---
title: "complication"
path: /documentation/pushkit/pkpushtype/complication
url: https://developer.apple.com/documentation/pushkit/pkpushtype/complication
kind: property
module: PushKit
platforms: "iOS 9.0+ (deprecated 13.0), iPadOS 9.0+ (deprecated 13.0), Mac Catalyst 9.0+ (deprecated 13.0), watchOS 6.0+"
---

# complication

*Type Property*

A push type for watchOS complications.

**Availability:** iOS 9.0+ (deprecated 13.0), iPadOS 9.0+ (deprecated 13.0), Mac Catalyst 9.0+ (deprecated 13.0), watchOS 6.0+

```swift
static let complication: PKPushType
```

## Discussion

Use this type of notification to deliver updated data related for your watchOS app’s complication. The watchOS app’s complication must be active on the user’s current clock face. If it is not, the system does not deliver pushes of this type. For watchOS 6 and later, send the push notification directly to Apple Watch. For watchOS 5 and earlier, you must send it to the iOS companion instead.

The time your watchOS app spends processing these push notifications counts against the budget allotted to your complication for updating itself. Don’t start any long-running tasks when processing the notification payload. In fact, it is recommended that you include all needed data in the payload so that your app can process that data quickly.

The system limits you to 50 push notifications per day. If you exceed the limit, subsequent pushes are not delivered.

## See Also

### Notification Types

- [`fileProvider`](fileprovider.md) — A push type for file provider updates.
- [`voIP`](voip.md) — A push type for Voice-over-IP (VoIP) call invitations.
