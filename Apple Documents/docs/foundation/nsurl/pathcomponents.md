---
title: "pathComponents"
path: /documentation/foundation/nsurl/pathcomponents
url: https://developer.apple.com/documentation/foundation/nsurl/pathcomponents
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pathComponents

*Instance Property*

An array containing the  path components. (read-only)

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var pathComponents: [String]? { get }
```

## Discussion

This property contains an array containing the individual path components of the URL, each unescaped using the [`replacingPercentEscapes(using:)`](../nsstring/replacingpercentescapes(using_)~b85208.md) method. For example, in the URL `file:///directory/directory%202/file`, the path components array would be `@[@"/", @"directory", @"directory 2", @"file"]`.

## See Also

### Accessing the Parts of the URL

- [`absoluteString`](absolutestring.md) — The URL string for the receiver as an absolute URL. (read-only)
- [`absoluteURL`](absoluteurl.md) — An absolute URL that refers to the same resource as the receiver. (read-only)
- [`baseURL`](baseurl.md) — The base URL. (read-only)
- [`fileSystemRepresentation`](filesystemrepresentation.md) — A C string containing the URL’s file system path. (read-only)
- [`fragment`](fragment.md) — The fragment identifier, conforming to RFC 1808. (read-only)
- [`host`](host.md) — The host, conforming to RFC 1808. (read-only)
- [`lastPathComponent`](lastpathcomponent.md) — The last path component. (read-only)
- [`parameterString`](parameterstring.md) — The parameter string conforming to RFC 1808. (read-only) *(deprecated)*
- [`password`](password.md) — The password conforming to RFC 1808. (read-only)
- [`path`](path.md) — The path, conforming to RFC 1808. (read-only)
- [`pathExtension`](pathextension.md) — The path extension. (read-only)
- [`port`](port.md) — The port, conforming to RFC 1808.
- [`query`](query.md) — The query string, conforming to RFC 1808.
- [`relativePath`](relativepath.md) — The relative path, conforming to RFC 1808. (read-only)
- [`relativeString`](relativestring.md) — A string representation of the relative portion of the URL. (read-only)
