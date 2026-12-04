---
title: "excludedCredentials"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest/excludedcredentials
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest/excludedcredentials
kind: property
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+"
---

# excludedCredentials

*Instance Property*

A list of passkeys that the relying party doesn’t accept for resolving the challenge.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+

```swift
var excludedCredentials: [ASAuthorizationPlatformPublicKeyCredentialDescriptor]? { get set }
```

## See Also

### Information about the assertion

- [`clientData`](clientdata-5dk66.md) — The client data to supply to the relying party.
- [`shouldShowHybridTransport`](shouldshowhybridtransport.md) — Whether a remote authenticator that communicates with the operating system using Bluetooth can resolve the challenge.
