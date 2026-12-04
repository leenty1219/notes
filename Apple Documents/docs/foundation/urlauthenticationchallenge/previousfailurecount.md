---
title: "previousFailureCount"
path: /documentation/foundation/urlauthenticationchallenge/previousfailurecount
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallenge/previousfailurecount
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# previousFailureCount

*Instance Property*

The receiver’s count of failed authentication attempts.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var previousFailureCount: Int { get }
```

## Discussion

The previous failure count includes failures from *all* protection spaces, not just the current one.

## See Also

### Getting properties of previous authentication attempts

- [`failureResponse`](failureresponse.md) — The URL response object representing the last authentication failure.
- [`proposedCredential`](proposedcredential.md) — The proposed credential for this challenge.
