---
title: "name"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/name
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/name
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# name

*Instance Property*

A user-visible name that identifies a credential.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var name: String { get set }
```

## See Also

### Getting the properties

- [`attestationPreference`](attestationpreference.md) — The type of attestation you’re requesting.
- [`challenge`](challenge.md) — Arbitrary data that the client signs as proof of a valid registration or attestation.
- [`displayName`](displayname.md) — A user-visible name for the credential, such as the account’s user name.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`userID`](userid.md) — Data that the relying party associates with the credential.
- [`userVerificationPreference`](userverificationpreference.md) — A preference for whether the authenticator attempts to verify the user at the time of sign-in.
