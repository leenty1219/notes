---
title: "challenge"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/challenge
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/challenge
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# challenge

*Instance Property*

Arbitrary data that the client signs as proof of a valid registration or attestation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var challenge: Data { get set }
```

## See Also

### Getting the properties

- [`attestationPreference`](attestationpreference.md) — The type of attestation you’re requesting.
- [`displayName`](displayname.md) — A user-visible name for the credential, such as the account’s user name.
- [`name`](name.md) — A user-visible name that identifies a credential.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`userID`](userid.md) — Data that the relying party associates with the credential.
- [`userVerificationPreference`](userverificationpreference.md) — A preference for whether the authenticator attempts to verify the user at the time of sign-in.
