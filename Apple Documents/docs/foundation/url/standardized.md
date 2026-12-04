---
title: "standardized"
path: /documentation/foundation/url/standardized
url: https://developer.apple.com/documentation/foundation/url/standardized
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# standardized

*Instance Property*

A version of the URL with any instances of “..” or “.” resolved in its path.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var standardized: URL { get }
```

## See Also

### Accessing URL representations

- [`baseURL`](baseurl.md) — The base URL.
- [`absoluteString`](absolutestring.md) — The absolute string for the URL.
- [`absoluteURL`](absoluteurl.md) — The absolute URL.
- [`relativePath`](relativepath.md) — The relative path of the URL if the URL conforms to RFC 3986, otherwise nil.
- [`relativeString`](relativestring.md) — The relative portion of a URL.
- [`standardizedFileURL`](standardizedfileurl.md) — A standardized version of the path of a file URL.
