---
title: "allowedCredentials"
path: /documentation/authenticationservices/aspasskeycredentialrequestparameters/allowedcredentials
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequestparameters/allowedcredentials
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# allowedCredentials

*Instance Property*

A list of passkey credentials that the relying party accepts for this challenge.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var allowedCredentials: [Data] { get }
```

## Discussion

If the array is empty, then the relying party accepts any passkey credential.

## See Also

### Viewing credential request parameters

- [`clientDataHash`](clientdatahash.md) — The client data that you sign as part of the response.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The relying party that issues the challenge.
- [`userVerificationPreference`](userverificationpreference.md) — The relying party’s preference for user verification.
