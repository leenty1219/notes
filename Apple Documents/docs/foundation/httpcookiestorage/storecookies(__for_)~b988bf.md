---
title: "storeCookies(_:for:)"
path: /documentation/foundation/httpcookiestorage/storecookies(_:for:)
url: https://developer.apple.com/documentation/foundation/httpcookiestorage/storecookies(_:for:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# storeCookies(_:for:)

*Instance Method*

Stores an array of cookies in the cookie storage, on behalf of the provided task, if the cookie accept policy permits.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func storeCookies(_ cookies: [HTTPCookie], for task: URLSessionTask)
```

## Parameters

- `cookies`: The cookies to add.
- `task`: The task that handles the response. Override this method and inspect this parameter if you need to alter your cookie storage strategy based on properties of the task.

## See Also

### Adding and removing cookies

- [`removeCookies(since:)`](removecookies(since_)~74d732.md) — Removes cookies that were stored after a given date.
- [`deleteCookie(_:)`](deletecookie(__)~567be3.md) — Deletes the specified cookie from the cookie storage.
- [`setCookie(_:)`](setcookie(__)~7e9cb5.md) — Stores a specified cookie in the cookie storage if the cookie accept policy permits.
- [`setCookies(_:for:mainDocumentURL:)`](setcookies(__for_maindocumenturl_)~dd0ae8.md) — Adds an array of cookies to the cookie storage if the storage’s cookie acceptance policy permits.
