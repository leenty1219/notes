---
title: "attestPendingKey(ofType:clientDataHash:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/attestpendingkey(oftype:clientdatahash:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/attestpendingkey(oftype:clientdatahash:)
kind: method
module: Authentication Services
platforms: "macOS 15.4+"
---

# attestPendingKey(ofType:clientDataHash:)

*Instance Method*

**Availability:** macOS 15.4+

```swift
func attestPendingKey(ofType pendingKeyType: ASAuthorizationProviderExtensionKeyType, clientDataHash: Data) async throws -> [SecCertificate]
```
