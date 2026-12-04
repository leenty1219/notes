---
title: "userVerificationPreference"
path: /documentation/authenticationservices/aspasskeycredentialrequestparameters/userverificationpreference
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequestparameters/userverificationpreference
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# userVerificationPreference

*Instance Property*

The relying party’s preference for user verification.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var userVerificationPreference: ASAuthorizationPublicKeyCredentialUserVerificationPreference { get }
```

## See Also

### Viewing credential request parameters

- [`allowedCredentials`](allowedcredentials.md) — A list of passkey credentials that the relying party accepts for this challenge.
- [`clientDataHash`](clientdatahash.md) — The client data that you sign as part of the response.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The relying party that issues the challenge.
