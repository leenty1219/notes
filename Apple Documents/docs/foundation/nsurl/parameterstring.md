---
title: "parameterString"
path: /documentation/foundation/nsurl/parameterstring
url: https://developer.apple.com/documentation/foundation/nsurl/parameterstring
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# parameterString

*Instance Property*

The parameter string conforming to RFC 1808. (read-only)

**Availability:** iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
var parameterString: String? { get }
```

## Discussion

This property contains the parameter string. Any percent-encoded characters are not unescaped. If the receiver does not conform to RFC 1808, this property contains `nil`.  For example, in the URL `file:///path/to/file;foo`, the parameter string is `foo`.

This property should not be confused with the [`query`](query.md) property, which also often contains a string of parameters.

## See Also

### Accessing the Parts of the URL

- [`absoluteString`](absolutestring.md) — The URL string for the receiver as an absolute URL. (read-only)
- [`absoluteURL`](absoluteurl.md) — An absolute URL that refers to the same resource as the receiver. (read-only)
- [`baseURL`](baseurl.md) — The base URL. (read-only)
- [`fileSystemRepresentation`](filesystemrepresentation.md) — A C string containing the URL’s file system path. (read-only)
- [`fragment`](fragment.md) — The fragment identifier, conforming to RFC 1808. (read-only)
- [`host`](host.md) — The host, conforming to RFC 1808. (read-only)
- [`lastPathComponent`](lastpathcomponent.md) — The last path component. (read-only)
- [`password`](password.md) — The password conforming to RFC 1808. (read-only)
- [`path`](path.md) — The path, conforming to RFC 1808. (read-only)
- [`pathComponents`](pathcomponents.md) — An array containing the  path components. (read-only)
- [`pathExtension`](pathextension.md) — The path extension. (read-only)
- [`port`](port.md) — The port, conforming to RFC 1808.
- [`query`](query.md) — The query string, conforming to RFC 1808.
- [`relativePath`](relativepath.md) — The relative path, conforming to RFC 1808. (read-only)
- [`relativeString`](relativestring.md) — A string representation of the relative portion of the URL. (read-only)
