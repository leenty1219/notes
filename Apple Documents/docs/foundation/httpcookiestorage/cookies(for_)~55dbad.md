---
title: "cookies(for:)"
path: /documentation/foundation/httpcookiestorage/cookies(for:)
url: https://developer.apple.com/documentation/foundation/httpcookiestorage/cookies(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cookies(for:)

*Instance Method*

Returns all the cookie storage’s cookies that are sent to a specified URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cookies(for URL: URL) -> [HTTPCookie]?
```

## Parameters

- `URL`: The URL to filter on.

## Return Value

An array of cookies whose URL matches the provided URL.

## Discussion

You can use the [`requestHeaderFields(with:)`](../httpcookie/requestheaderfields(with_)~aa2a41.md) method of [`HTTPCookie`](../httpcookie.md) to turn the array returned by this method into a set of header fields to add to a [`URLRequest`](../urlrequest.md) object (or [`NSMutableURLRequest`](../nsmutableurlrequest.md) in Objective-C).

If you override this method, also override [`getCookiesFor(_:completionHandler:)`](getcookiesfor(__completionhandler_)~3b3d64.md).

## See Also

### Retrieving cookies

- [`cookies`](cookies.md) — The cookie storage’s cookies.
- [`getCookiesFor(_:completionHandler:)`](getcookiesfor(__completionhandler_)~3b3d64.md) — Fetches cookies relevant to the specified task and passes them to the completion handler.
- [`sortedCookies(using:)`](sortedcookies(using_)~8ced2f.md) — Returns all of the cookie storage’s cookies, sorted according to a given set of sort descriptors.
