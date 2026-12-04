---
title: "clientData"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest/clientdata-5dk66
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest/clientdata-5dk66
kind: property
module: Authentication Services
platforms: "Mac Catalyst 16.6+, macOS 13.5+"
---

# clientData

*Instance Property*

The client data to supply to the relying party.

**Availability:** Mac Catalyst 16.6+, macOS 13.5+

```swift
var clientData: ASPublicKeyCredentialClientData? { get }
```

## See Also

### Information about the assertion

- [`excludedCredentials`](excludedcredentials.md) — A list of passkeys that the relying party doesn’t accept for resolving the challenge.
- [`shouldShowHybridTransport`](shouldshowhybridtransport.md) — Whether a remote authenticator that communicates with the operating system using Bluetooth can resolve the challenge.
