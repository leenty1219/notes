---
title: "allowedCredentials"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest/allowedcredentials
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest/allowedcredentials
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# allowedCredentials

*Instance Property*

A list of allowed credential descriptors the user attempts to sign in with.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
var allowedCredentials: [any ASAuthorizationPublicKeyCredentialDescriptor] { get set }
```

## See Also

### Getting the properties

- [`challenge`](challenge.md) — The challenge to sign.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`userVerificationPreference`](userverificationpreference.md) — A preference that indicates whether the authenticator attempts to verify the user at the time of sign-in.
