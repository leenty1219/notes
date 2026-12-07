---
title: "relativePath"
path: /documentation/foundation/url/relativepath
url: https://developer.apple.com/documentation/foundation/url/relativepath
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# relativePath

*Instance Property*

The relative path of the URL if the URL conforms to RFC 3986, otherwise nil.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var relativePath: String { get }
```

## Return Value

The relative path, or an empty string if the URL has an empty path.

## Discussion

> **Note**
>
>  This function resolve against the base `URL`.

## See Also

### Accessing URL representations

- [`baseURL`](baseurl.md) — The base URL.
- [`absoluteString`](absolutestring.md) — The absolute string for the URL.
- [`absoluteURL`](absoluteurl.md) — The absolute URL.
- [`relativeString`](relativestring.md) — The relative portion of a URL.
- [`standardized`](standardized.md) — A version of the URL with any instances of “..” or “.” resolved in its path.
- [`standardizedFileURL`](standardizedfileurl.md) — A standardized version of the path of a file URL.
