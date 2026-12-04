---
title: "excludedCredentials"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialregistrationrequest/excludedcredentials
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialregistrationrequest/excludedcredentials
kind: property
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# excludedCredentials

*Instance Property*

An array of excluded parameters for the credential.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var excludedCredentials: [ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor] { get set }
```

## See Also

### Getting the properties

- [`credentialParameters`](credentialparameters.md) — An array of parameters for the credential.
- [`residentKeyPreference`](residentkeypreference.md) — The preference that indicates where the resident key resides.
