---
title: "path"
path: /documentation/foundation/url/path
url: https://developer.apple.com/documentation/foundation/url/path
kind: property
module: Foundation
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# path

*Instance Property*

The path component of the URL if the URL conforms to RFC 3986; otherwise, an empty string.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var path: String { get }
```

## Return Value

The path, or an empty string if the URL has an empty path.

## Discussion

> **Note**
>
>  This function resolves against the base `URL`.

New code should use [`path(percentEncoded:)`](path(percentencoded_)~ac28d2.md) instead of this property.

## See Also

### Accessing the parts of a URL

- [`fragment(percentEncoded:)`](fragment(percentencoded_)~792b54.md) — Returns the fragment component of the URL, optionally removing any percent-encoding.
- [`fragment`](fragment.md) — The fragment component of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`host(percentEncoded:)`](host(percentencoded_)~2ce0b2.md) — Returns the host component of the URL, optionally removing any percent-encoding.
- [`host`](host.md) — The host component of a URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`lastPathComponent`](lastpathcomponent.md) — The last path component of the URL, or an empty string if the path is an empty string.
- [`path(percentEncoded:)`](path(percentencoded_)~ac28d2.md) — Returns the path component of the URL, optionally removing any percent-encoding.
- [`password(percentEncoded:)`](password(percentencoded_)~627900.md) — Returns the password component of the URL, optionally removing any percent-encoding.
- [`password`](password.md) — The password component of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`pathComponents`](pathcomponents.md) — The path components of the URL, or an empty array if the path is an empty string.
- [`pathExtension`](pathextension.md) — The path extension of the URL, or an empty string if the path is an empty string.
- [`port`](port.md) — The port component of the URL if the URL conforms to RFC 3986; otherwise, nil.
- [`query(percentEncoded:)`](query(percentencoded_)~9401c0.md) — Returns the query component of the URL, optionally removing any percent-encoding.
- [`query`](query.md) — The query of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`scheme`](scheme.md) — The scheme of the URL.
- [`user(percentEncoded:)`](user(percentencoded_)~735495.md) — Returns the user component of the URL, optionally removing any percent-encoding.
