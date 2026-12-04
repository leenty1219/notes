---
title: "failureResponse"
path: /documentation/foundation/urlauthenticationchallenge/failureresponse
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallenge/failureresponse
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# failureResponse

*Instance Property*

The URL response object representing the last authentication failure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var failureResponse: URLResponse? { get }
```

## Discussion

This value is `nil` if the protocol doesn’t use responses to indicate an authentication failure.

## See Also

### Related Documentation

- [`error`](error.md) — The error object representing the last authentication failure.

### Getting properties of previous authentication attempts

- [`previousFailureCount`](previousfailurecount.md) — The receiver’s count of failed authentication attempts.
- [`proposedCredential`](proposedcredential.md) — The proposed credential for this challenge.
