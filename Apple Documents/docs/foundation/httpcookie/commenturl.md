---
title: "commentURL"
path: /documentation/foundation/httpcookie/commenturl
url: https://developer.apple.com/documentation/foundation/httpcookie/commenturl
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# commentURL

*Instance Property*

The cookie’s comment URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var commentURL: URL? { get }
```

## Discussion

This value is `nil` if the cookie has no comment URL. This value specifies a URL that can be presented to the user as a link for further information about this cookie.

## See Also

### Getting user-readable cookie metadata

- [`comment`](comment.md) — The cookie’s comment string.
