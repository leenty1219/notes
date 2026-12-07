---
title: "NSURLRequest.Attribution.user"
path: /documentation/foundation/nsurlrequest/attribution-swift.enum/user
url: https://developer.apple.com/documentation/foundation/nsurlrequest/attribution-swift.enum/user
kind: case
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NSURLRequest.Attribution.user

*Case*

The user explicitly directs the app to make a network request.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
case user
```

## Discussion

Use this value for the [`attribution`](../../urlrequest/attribution-swift.property.md) parameter of a URL request that satisfies a user request to access an explicit, unmodified URL. In all other cases, use the [`NSURLRequest.Attribution.developer`](developer.md) value instead.

## See Also

### Request sources

- [`NSURLRequest.Attribution.developer`](developer.md) — A developer-initiated network request.
