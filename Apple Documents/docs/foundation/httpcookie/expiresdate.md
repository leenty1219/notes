---
title: "expiresDate"
path: /documentation/foundation/httpcookie/expiresdate
url: https://developer.apple.com/documentation/foundation/httpcookie/expiresdate
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# expiresDate

*Instance Property*

The cookie’s expiration date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var expiresDate: Date? { get }
```

## Discussion

This value is `nil` if there is no specific expiration date, as with session-only cookies. The expiration date is the date when the cookie should be deleted.

## See Also

### Determining cookie lifespan

- [`isSessionOnly`](issessiononly.md) — A Boolean value that indicates whether the cookie should be discarded at the end of the session (regardless of expiration date).
