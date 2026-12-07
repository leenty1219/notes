---
title: "beginKeyRotation(_:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/beginkeyrotation(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/beginkeyrotation(_:)
kind: method
module: Authentication Services
platforms: "macOS 15.0+"
---

# beginKeyRotation(_:)

*Instance Method*

**Availability:** macOS 15.0+

```swift
func beginKeyRotation(_ keyType: ASAuthorizationProviderExtensionKeyType) -> SecKey?
```

## Parameters

- `keyType`: The key type to retrieve.

## Discussion

Generates a new key for the specified platform SSO key type using the strongest supported key strength returning the new key.  Nil is returned if there is an error generating the new key.
