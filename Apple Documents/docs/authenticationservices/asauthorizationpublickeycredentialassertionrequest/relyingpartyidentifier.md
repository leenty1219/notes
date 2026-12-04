---
title: "relyingPartyIdentifier"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest/relyingpartyidentifier
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest/relyingpartyidentifier
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# relyingPartyIdentifier

*Instance Property*

The domain name of the website for the credential.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var relyingPartyIdentifier: String { get set }
```

## See Also

### Getting the properties

- [`challenge`](challenge.md) — The challenge to sign.
- [`allowedCredentials`](allowedcredentials.md) — A list of allowed credential descriptors the user attempts to sign in with.
- [`userVerificationPreference`](userverificationpreference.md) — A preference that indicates whether the authenticator attempts to verify the user at the time of sign-in.
