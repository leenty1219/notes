---
title: "sortedCookies(using:)"
path: /documentation/foundation/httpcookiestorage/sortedcookies(using:)
url: https://developer.apple.com/documentation/foundation/httpcookiestorage/sortedcookies(using:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortedCookies(using:)

*Instance Method*

Returns all of the cookie storage’s cookies, sorted according to a given set of sort descriptors.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortedCookies(using sortOrder: [NSSortDescriptor]) -> [HTTPCookie]
```

## Parameters

- `sortOrder`: The sort descriptors to use for sorting, as an array of [`NSSortDescriptor`](../nssortdescriptor.md) objects.

## Return Value

The cookie storage’s cookies, sorted according to `sortOrder`, as an array of [`HTTPCookie`](../httpcookie.md) objects.

## See Also

### Retrieving cookies

- [`cookies`](cookies.md) — The cookie storage’s cookies.
- [`getCookiesFor(_:completionHandler:)`](getcookiesfor(__completionhandler_)~3b3d64.md) — Fetches cookies relevant to the specified task and passes them to the completion handler.
- [`cookies(for:)`](cookies(for_)~55dbad.md) — Returns all the cookie storage’s cookies that are sent to a specified URL.
