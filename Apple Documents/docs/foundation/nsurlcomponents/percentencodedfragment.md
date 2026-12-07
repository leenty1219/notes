---
title: "percentEncodedFragment"
path: /documentation/foundation/nsurlcomponents/percentencodedfragment
url: https://developer.apple.com/documentation/foundation/nsurlcomponents/percentencodedfragment
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# percentEncodedFragment

*Instance Property*

The fragment URL component (the part after a `#` symbol) expressed as a URL-encoded string, or `nil` if not present.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var percentEncodedFragment: String? { get set }
```

## Discussion

For example, in the URL `http://www.example.com/index.html#jumpLocation`, the fragment is `jumpLocation`.

If you set this value to something that is not a valid, percent-encoded string, this class throws an exception.

## See Also

### Accessing components in URL-encoded format

- [`percentEncodedHost`](percentencodedhost.md) — The host URL subcomponent expressed as a URL-encoded string, or `nil` if not present. *(deprecated)*
- [`percentEncodedPassword`](percentencodedpassword.md) — The password URL subcomponent expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedPath`](percentencodedpath.md) — The path URL component expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedQuery`](percentencodedquery.md) — The query URL component expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedUser`](percentencodeduser.md) — The username URL subcomponent expressed as a URL-encoded string, or `nil` if not present.
