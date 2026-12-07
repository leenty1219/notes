---
title: "absoluteString"
path: /documentation/foundation/nsurl/absolutestring
url: https://developer.apple.com/documentation/foundation/nsurl/absolutestring
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# absoluteString

*Instance Property*

The URL string for the receiver as an absolute URL. (read-only)

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var absoluteString: String? { get }
```

## Discussion

This property’s value is calculated by resolving the receiver’s string against its base according to the algorithm given in RFC 1808.

## See Also

### Accessing the Parts of the URL

- [`absoluteURL`](absoluteurl.md) — An absolute URL that refers to the same resource as the receiver. (read-only)
- [`baseURL`](baseurl.md) — The base URL. (read-only)
- [`fileSystemRepresentation`](filesystemrepresentation.md) — A C string containing the URL’s file system path. (read-only)
- [`fragment`](fragment.md) — The fragment identifier, conforming to RFC 1808. (read-only)
- [`host`](host.md) — The host, conforming to RFC 1808. (read-only)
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
