---
title: "proposedCredential"
path: /documentation/foundation/urlauthenticationchallenge/proposedcredential
url: https://developer.apple.com/documentation/foundation/urlauthenticationchallenge/proposedcredential
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# proposedCredential

*Instance Property*

The proposed credential for this challenge.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var proposedCredential: URLCredential? { get }
```

## Discussion

This method returns `nil` if there is no default credential for this challenge.

If you have previously attempted to authenticate and failed, this method returns the most recent failed credential.

If the proposed credential is not `nil` and returns [`true`](../../swift/true.md) when you call its [`hasPassword`](../urlcredential/haspassword.md) method, then the credential is ready to use as-is. If the proposed credential’s [`hasPassword`](../urlcredential/haspassword.md) method returns [`false`](../../swift/false.md), then the credential provides a default user name, and the client must prompt the user for a corresponding password.

## See Also

### Getting properties of previous authentication attempts

- [`failureResponse`](failureresponse.md) — The URL response object representing the last authentication failure.
- [`previousFailureCount`](previousfailurecount.md) — The receiver’s count of failed authentication attempts.
