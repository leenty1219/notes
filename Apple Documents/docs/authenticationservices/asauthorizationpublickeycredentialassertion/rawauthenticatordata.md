---
title: "rawAuthenticatorData"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialassertion/rawauthenticatordata
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialassertion/rawauthenticatordata
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# rawAuthenticatorData

*Instance Property*

A byte sequence that contains additional information about the credential.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var rawAuthenticatorData: Data! { get }
```

## Discussion

This authenticator data object contains additional information about the credential. To learn more, see the [W3C Web Authentication specification](https://www.w3.org/TR/webauthn-2/#authenticator-data).

## See Also

### Getting the properties

- [`signature`](signature.md) — The signature for the assertion.
- [`userID`](userid.md) — A user identifier for the assertion.
