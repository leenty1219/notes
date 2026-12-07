---
title: "userVerificationPreference"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/userverificationpreference
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/userverificationpreference
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# userVerificationPreference

*Instance Property*

A preference for whether the authenticator attempts to verify the user at the time of sign-in.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var userVerificationPreference: ASAuthorizationPublicKeyCredentialUserVerificationPreference { get set }
```

## See Also

### Getting the properties

- [`attestationPreference`](attestationpreference.md) — The type of attestation you’re requesting.
- [`challenge`](challenge.md) — Arbitrary data that the client signs as proof of a valid registration or attestation.
- [`displayName`](displayname.md) — A user-visible name for the credential, such as the account’s user name.
- [`name`](name.md) — A user-visible name that identifies a credential.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`userID`](userid.md) — Data that the relying party associates with the credential.
