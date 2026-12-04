---
title: "comment"
path: /documentation/foundation/httpcookie/comment
url: https://developer.apple.com/documentation/foundation/httpcookie/comment
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# comment

*Instance Property*

The cookie’s comment string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var comment: String? { get }
```

## Discussion

This value is `nil` if the cookie has no comment. You can present this string to the user, explaining the contents and purpose of this cookie.

## See Also

### Getting user-readable cookie metadata

- [`commentURL`](commenturl.md) — The cookie’s comment URL.
