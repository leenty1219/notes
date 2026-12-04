---
title: "fragment(percentEncoded:)"
path: /documentation/foundation/url/fragment(percentencoded:)
url: https://developer.apple.com/documentation/foundation/url/fragment(percentencoded:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# fragment(percentEncoded:)

*Instance Method*

Returns the fragment component of the URL, optionally removing any percent-encoding.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func fragment(percentEncoded: Bool = true) -> String?
```

## Parameters

- `percentEncoded`: A Boolean value that indicates whether the URL percent-encodes any unreserved characters. Defaults to `true`.

## Return Value

The fragment component of the URL, optionally percent-encoding any unreserved characters.

## Discussion

The system doesn’t allow certain characters in the URL fragment component, so [`URL`](../url.md) percent-encodes those characters to create a valid URL. Calling this function with `percentEncoded = false` removes any percent-encoding and returns the unencoded fragment.

If the URL doesn’t contain a fragment component according to [RFC 3986](https://www.ietf.org/rfc/rfc3986.txt), this function returns `nil`.

## See Also

### Accessing the parts of a URL

- [`fragment`](fragment.md) — The fragment component of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`host(percentEncoded:)`](host(percentencoded_)~2ce0b2.md) — Returns the host component of the URL, optionally removing any percent-encoding.
- [`host`](host.md) — The host component of a URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`lastPathComponent`](lastpathcomponent.md) — The last path component of the URL, or an empty string if the path is an empty string.
- [`path(percentEncoded:)`](path(percentencoded_)~ac28d2.md) — Returns the path component of the URL, optionally removing any percent-encoding.
- [`path`](path.md) — The path component of the URL if the URL conforms to RFC 3986; otherwise, an empty string. *(deprecated)*
- [`password(percentEncoded:)`](password(percentencoded_)~627900.md) — Returns the password component of the URL, optionally removing any percent-encoding.
- [`password`](password.md) — The password component of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`pathComponents`](pathcomponents.md) — The path components of the URL, or an empty array if the path is an empty string.
- [`pathExtension`](pathextension.md) — The path extension of the URL, or an empty string if the path is an empty string.
- [`port`](port.md) — The port component of the URL if the URL conforms to RFC 3986; otherwise, nil.
- [`query(percentEncoded:)`](query(percentencoded_)~9401c0.md) — Returns the query component of the URL, optionally removing any percent-encoding.
- [`query`](query.md) — The query of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`scheme`](scheme.md) — The scheme of the URL.
- [`user(percentEncoded:)`](user(percentencoded_)~735495.md) — Returns the user component of the URL, optionally removing any percent-encoding.
