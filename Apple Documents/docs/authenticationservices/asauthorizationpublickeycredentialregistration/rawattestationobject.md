---
title: "rawAttestationObject"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialregistration/rawattestationobject
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialregistration/rawattestationobject
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# rawAttestationObject

*Instance Property*

A data object that contains the returned attestation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var rawAttestationObject: Data? { get }
```

## Discussion

This object contains the public key. If you request it, it also contains the attestation statement. To learn more, see the [W3C Web Authentication specification](https://www.w3.org/TR/webauthn-2/#attestation-object).
