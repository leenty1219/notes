---
title: "deleteCookie(_:)"
path: /documentation/foundation/httpcookiestorage/deletecookie(_:)
url: https://developer.apple.com/documentation/foundation/httpcookiestorage/deletecookie(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deleteCookie(_:)

*Instance Method*

Deletes the specified cookie from the cookie storage.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func deleteCookie(_ cookie: HTTPCookie)
```

## Parameters

- `cookie`: The cookie to delete.

## See Also

### Adding and removing cookies

- [`removeCookies(since:)`](removecookies(since_)~74d732.md) — Removes cookies that were stored after a given date.
- [`setCookie(_:)`](setcookie(__)~7e9cb5.md) — Stores a specified cookie in the cookie storage if the cookie accept policy permits.
- [`setCookies(_:for:mainDocumentURL:)`](setcookies(__for_maindocumenturl_)~dd0ae8.md) — Adds an array of cookies to the cookie storage if the storage’s cookie acceptance policy permits.
- [`storeCookies(_:for:)`](storecookies(__for_)~b988bf.md) — Stores an array of cookies in the cookie storage, on behalf of the provided task, if the cookie accept policy permits.
