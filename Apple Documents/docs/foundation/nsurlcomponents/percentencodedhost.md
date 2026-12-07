---
title: "percentEncodedHost"
path: /documentation/foundation/nsurlcomponents/percentencodedhost
url: https://developer.apple.com/documentation/foundation/nsurlcomponents/percentencodedhost
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# percentEncodedHost

*Instance Property*

The host URL subcomponent expressed as a URL-encoded string, or `nil` if not present.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var percentEncodedHost: String? { get set }
```

## Discussion

For example, in the URL `http://www.example.com/index.html`, the host is `www.example.com`.

If you set this value to something that is not a valid, percent-encoded string, this class throws an exception.

## See Also

### Accessing components in URL-encoded format

- [`percentEncodedFragment`](percentencodedfragment.md) — The fragment URL component (the part after a `#` symbol) expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedPassword`](percentencodedpassword.md) — The password URL subcomponent expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedPath`](percentencodedpath.md) — The path URL component expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedQuery`](percentencodedquery.md) — The query URL component expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedUser`](percentencodeduser.md) — The username URL subcomponent expressed as a URL-encoded string, or `nil` if not present.
