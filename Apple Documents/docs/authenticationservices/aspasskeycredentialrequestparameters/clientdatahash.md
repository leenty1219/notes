---
title: "clientDataHash"
path: /documentation/authenticationservices/aspasskeycredentialrequestparameters/clientdatahash
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequestparameters/clientdatahash
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# clientDataHash

*Instance Property*

The client data that you sign as part of the response.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var clientDataHash: Data { get }
```

## See Also

### Viewing credential request parameters

- [`allowedCredentials`](allowedcredentials.md) — A list of passkey credentials that the relying party accepts for this challenge.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The relying party that issues the challenge.
- [`userVerificationPreference`](userverificationpreference.md) — The relying party’s preference for user verification.
