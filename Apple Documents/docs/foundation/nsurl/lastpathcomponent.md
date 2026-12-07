---
title: "lastPathComponent"
path: /documentation/foundation/nsurl/lastpathcomponent
url: https://developer.apple.com/documentation/foundation/nsurl/lastpathcomponent
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lastPathComponent

*Instance Property*

The last path component. (read-only)

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var lastPathComponent: String? { get }
```

## Discussion

This property contains the last path component, unescaped using the [`replacingPercentEscapes(using:)`](../nsstring/replacingpercentescapes(using_)~b85208.md) method.  For example, in the URL `file:///path/to/file`, the last path component is `file`.

## See Also

### Accessing the Parts of the URL

- [`absoluteString`](absolutestring.md) — The URL string for the receiver as an absolute URL. (read-only)
- [`absoluteURL`](absoluteurl.md) — An absolute URL that refers to the same resource as the receiver. (read-only)
- [`baseURL`](baseurl.md) — The base URL. (read-only)
- [`fileSystemRepresentation`](filesystemrepresentation.md) — A C string containing the URL’s file system path. (read-only)
- [`fragment`](fragment.md) — The fragment identifier, conforming to RFC 1808. (read-only)
- [`host`](host.md) — The host, conforming to RFC 1808. (read-only)
- [`parameterString`](parameterstring.md) — The parameter string conforming to RFC 1808. (read-only) *(deprecated)*
- [`password`](password.md) — The password conforming to RFC 1808. (read-only)
- [`path`](path.md) — The path, conforming to RFC 1808. (read-only)
- [`pathComponents`](pathcomponents.md) — An array containing the  path components. (read-only)
- [`pathExtension`](pathextension.md) — The path extension. (read-only)
- [`port`](port.md) — The port, conforming to RFC 1808.
- [`query`](query.md) — The query string, conforming to RFC 1808.
- [`relativePath`](relativepath.md) — The relative path, conforming to RFC 1808. (read-only)
- [`relativeString`](relativestring.md) — A string representation of the relative portion of the URL. (read-only)
