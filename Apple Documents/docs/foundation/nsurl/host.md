---
title: "host"
path: /documentation/foundation/nsurl/host
url: https://developer.apple.com/documentation/foundation/nsurl/host
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# host

*Instance Property*

The host, conforming to RFC 1808. (read-only)

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var host: String? { get }
```

## Discussion

This property contains the host, unescaped using the [`replacingPercentEscapes(using:)`](../nsstring/replacingpercentescapes(using_)~b85208.md) method. If the receiver does not conform to RFC 1808, this property contains `nil`. For example, in the URL `http://www.example.com/index.html`, the host is `www.example.com`.

## See Also

### Accessing the Parts of the URL

- [`absoluteString`](absolutestring.md) — The URL string for the receiver as an absolute URL. (read-only)
- [`absoluteURL`](absoluteurl.md) — An absolute URL that refers to the same resource as the receiver. (read-only)
- [`baseURL`](baseurl.md) — The base URL. (read-only)
- [`fileSystemRepresentation`](filesystemrepresentation.md) — A C string containing the URL’s file system path. (read-only)
- [`fragment`](fragment.md) — The fragment identifier, conforming to RFC 1808. (read-only)
- [`lastPathComponent`](lastpathcomponent.md) — The last path component. (read-only)
- [`parameterString`](parameterstring.md) — The parameter string conforming to RFC 1808. (read-only) *(deprecated)*
- [`password`](password.md) — The password conforming to RFC 1808. (read-only)
- [`path`](path.md) — The path, conforming to RFC 1808. (read-only)
- [`pathComponents`](pathcomponents.md) — An array containing the  path components. (read-only)
- [`pathExtension`](pathextension.md) — The path extension. (read-only)
- [`port`](port.md) — The port, conforming to RFC 1808.
- [`query`](query.md) — The query string, conforming to RFC 1808.
- [`relativePath`](relativepath.md) — The relative path, conforming to RFC 1808. (read-only)
- [`relativeString`](relativestring.md) — A string representation of the relative portion of the URL. (read-only)
