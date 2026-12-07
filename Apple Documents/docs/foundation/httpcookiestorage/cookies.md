---
title: "cookies"
path: /documentation/foundation/httpcookiestorage/cookies
url: https://developer.apple.com/documentation/foundation/httpcookiestorage/cookies
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cookies

*Instance Property*

The cookie storage’s cookies.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var cookies: [HTTPCookie]? { get }
```

## Discussion

If you want to sort the cookie storage’s cookies, you should use the [`sortedCookies(using:)`](sortedcookies(using_)~8ced2f.md) method instead of sorting the result of this method.

## See Also

### Retrieving cookies

- [`getCookiesFor(_:completionHandler:)`](getcookiesfor(__completionhandler_)~3b3d64.md) — Fetches cookies relevant to the specified task and passes them to the completion handler.
- [`cookies(for:)`](cookies(for_)~55dbad.md) — Returns all the cookie storage’s cookies that are sent to a specified URL.
- [`sortedCookies(using:)`](sortedcookies(using_)~8ced2f.md) — Returns all of the cookie storage’s cookies, sorted according to a given set of sort descriptors.
