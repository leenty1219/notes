---
title: "removeCookies(since:)"
path: /documentation/foundation/httpcookiestorage/removecookies(since:)
url: https://developer.apple.com/documentation/foundation/httpcookiestorage/removecookies(since:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCookies(since:)

*Instance Method*

Removes cookies that were stored after a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeCookies(since date: Date)
```

## Parameters

- `date`: The date after which cookies should be removed.

## See Also

### Adding and removing cookies

- [`deleteCookie(_:)`](deletecookie(__)~567be3.md) — Deletes the specified cookie from the cookie storage.
- [`setCookie(_:)`](setcookie(__)~7e9cb5.md) — Stores a specified cookie in the cookie storage if the cookie accept policy permits.
- [`setCookies(_:for:mainDocumentURL:)`](setcookies(__for_maindocumenturl_)~dd0ae8.md) — Adds an array of cookies to the cookie storage if the storage’s cookie acceptance policy permits.
- [`storeCookies(_:for:)`](storecookies(__for_)~b988bf.md) — Stores an array of cookies in the cookie storage, on behalf of the provided task, if the cookie accept policy permits.
