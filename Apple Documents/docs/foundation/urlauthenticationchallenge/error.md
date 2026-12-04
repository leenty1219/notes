---
title: "error"
path: /documentation/foundation/urlauthenticationchallenge/error
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallenge/error
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# error

*Instance Property*

The error object representing the last authentication failure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var error: (any Error)? { get }
```

## Discussion

This value is `nil` if the protocol doesn’t use errors to indicate an authentication failure.

## See Also

### Related Documentation

- [`failureResponse`](failureresponse.md) — The URL response object representing the last authentication failure.
