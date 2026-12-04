---
title: "challenge"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest/challenge
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest/challenge
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# challenge

*Instance Property*

The challenge to sign.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var challenge: Data { get set }
```

## See Also

### Getting the properties

- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`allowedCredentials`](allowedcredentials.md) — A list of allowed credential descriptors the user attempts to sign in with.
- [`userVerificationPreference`](userverificationpreference.md) — A preference that indicates whether the authenticator attempts to verify the user at the time of sign-in.
