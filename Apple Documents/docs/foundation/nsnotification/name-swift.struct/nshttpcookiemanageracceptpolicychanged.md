---
title: "NSHTTPCookieManagerAcceptPolicyChanged"
path: /documentation/foundation/nsnotification/name-swift.struct/nshttpcookiemanageracceptpolicychanged
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nshttpcookiemanageracceptpolicychanged
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSHTTPCookieManagerAcceptPolicyChanged

*Type Property*

A notification posted when the acceptance policy of the cookie storage has changed.

**Availability:** iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
static let NSHTTPCookieManagerAcceptPolicyChanged: NSNotification.Name
```

## Discussion

In macOS, cookies are shared among applications, meaning this notification can be received as a result of another application’s actions. Cookies are not shared among applications in iOS.

The notification’s [`object`](../../notification/object.md) is the [`HTTPCookieStorage`](../../httpcookiestorage.md) instance. This notification does not contain a [`userInfo`](../../notification/userinfo.md) dictionary.

## See Also

### Tracking cookie storage changes

- [`NSHTTPCookieManagerCookiesChanged`](nshttpcookiemanagercookieschanged.md) — A notification posted when the cookies stored in the cookie storage have changed.
- [`HTTPCookieStorage.CookiesChangedMessage`](../../httpcookiestorage/cookieschangedmessage.md) — A message a cookie storage instance sends when its cookies change.
