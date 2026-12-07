---
title: "attestKey(ofType:clientDataHash:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/attestkey(oftype:clientdatahash:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/attestkey(oftype:clientdatahash:)
kind: method
module: Authentication Services
platforms: "macOS 15.4+"
---

# attestKey(ofType:clientDataHash:)

*Instance Method*

**Availability:** macOS 15.4+

```swift
func attestKey(ofType keyType: ASAuthorizationProviderExtensionKeyType, clientDataHash: Data) async throws -> [SecCertificate]
```
