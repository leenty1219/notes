---
title: "percentEncodedUser"
path: /documentation/foundation/nsurlcomponents/percentencodeduser
url: https://developer.apple.com/documentation/foundation/nsurlcomponents/percentencodeduser
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# percentEncodedUser

*Instance Property*

The username URL subcomponent expressed as a URL-encoded string, or `nil` if not present.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var percentEncodedUser: String? { get set }
```

## Discussion

For example, in the URL `http://username:password@www.example.com/index.html`, the user is `username`.

If you set this value to something that is not a valid, percent-encoded string, this class throws an exception.

## See Also

### Accessing components in URL-encoded format

- [`percentEncodedFragment`](percentencodedfragment.md) — The fragment URL component (the part after a `#` symbol) expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedHost`](percentencodedhost.md) — The host URL subcomponent expressed as a URL-encoded string, or `nil` if not present. *(deprecated)*
- [`percentEncodedPassword`](percentencodedpassword.md) — The password URL subcomponent expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedPath`](percentencodedpath.md) — The path URL component expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedQuery`](percentencodedquery.md) — The query URL component expressed as a URL-encoded string, or `nil` if not present.
