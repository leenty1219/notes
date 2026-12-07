---
title: "credentialParameters"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialregistrationrequest/credentialparameters
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialregistrationrequest/credentialparameters
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# credentialParameters

*Instance Property*

An array of parameters for the credential.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var credentialParameters: [ASAuthorizationPublicKeyCredentialParameters] { get set }
```

## See Also

### Getting the properties

- [`excludedCredentials`](excludedcredentials.md) — An array of excluded parameters for the credential.
- [`residentKeyPreference`](residentkeypreference.md) — The preference that indicates where the resident key resides.
