---
title: "httpCookieAcceptPolicy"
path: /documentation/foundation/urlsessionconfiguration/httpcookieacceptpolicy
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/httpcookieacceptpolicy
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpCookieAcceptPolicy

*Instance Property*

A policy constant that determines when cookies should be accepted.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpCookieAcceptPolicy: HTTPCookie.AcceptPolicy { get set }
```

## Discussion

This property determines the cookie accept policy for all tasks within sessions based on this configuration.

The default value is [`HTTPCookie.AcceptPolicy.onlyFromMainDocumentDomain`](../httpcookie/acceptpolicy/onlyfrommaindocumentdomain.md). You can change it to any of the constants defined in the [`HTTPCookie.AcceptPolicy`](../httpcookie/acceptpolicy.md) enumerated type.

If you want more direct control over what cookies are accepted, set this value to [`HTTPCookie.AcceptPolicy.never`](../httpcookie/acceptpolicy/never.md) and then use the [`allHeaderFields`](../httpurlresponse/allheaderfields.md) and [`cookies(withResponseHeaderFields:for:)`](../httpcookie/cookies(withresponseheaderfields_for_)~5a2aaa.md) methods to extract cookies from the URL response object yourself.

## See Also

### Setting cookie policies

- [`httpShouldSetCookies`](httpshouldsetcookies.md) — A Boolean value that determines whether requests should contain cookies from the cookie store.
- [`httpCookieStorage`](httpcookiestorage.md) — The cookie store for storing cookies within this session.
- [`HTTPCookie`](../httpcookie.md) — A representation of an HTTP cookie.
