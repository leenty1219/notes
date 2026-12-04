---
title: "shouldShowHybridTransport"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest/shouldshowhybridtransport
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest/shouldshowhybridtransport
kind: property
module: Authentication Services
platforms: "Mac Catalyst 16.6+, macOS 13.5+"
---

# shouldShowHybridTransport

*Instance Property*

Whether a remote authenticator that communicates with the operating system using Bluetooth can resolve the challenge.

**Availability:** Mac Catalyst 16.6+, macOS 13.5+

```swift
var shouldShowHybridTransport: Bool { get set }
```

## See Also

### Information about the assertion

- [`clientData`](clientdata-5dk66.md) — The client data to supply to the relying party.
- [`excludedCredentials`](excludedcredentials.md) — A list of passkeys that the relying party doesn’t accept for resolving the challenge.
