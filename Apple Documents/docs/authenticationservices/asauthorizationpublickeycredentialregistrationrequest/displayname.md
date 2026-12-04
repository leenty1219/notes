---
title: "displayName"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/displayname
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest/displayname
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# displayName

*Instance Property*

A user-visible name for the credential, such as the account’s user name.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var displayName: String? { get set }
```

## See Also

### Getting the properties

- [`attestationPreference`](attestationpreference.md) — The type of attestation you’re requesting.
- [`challenge`](challenge.md) — Arbitrary data that the client signs as proof of a valid registration or attestation.
- [`name`](name.md) — A user-visible name that identifies a credential.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`userID`](userid.md) — Data that the relying party associates with the credential.
- [`userVerificationPreference`](userverificationpreference.md) — A preference for whether the authenticator attempts to verify the user at the time of sign-in.
