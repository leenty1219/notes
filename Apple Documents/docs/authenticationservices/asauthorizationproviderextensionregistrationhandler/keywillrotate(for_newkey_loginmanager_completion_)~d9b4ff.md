---
title: "keyWillRotate(for:newKey:loginManager:completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/keywillrotate(for:newkey:loginmanager:completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/keywillrotate(for:newkey:loginmanager:completion:)
kind: method
module: Authentication Services
platforms: "macOS 15.0+"
---

# keyWillRotate(for:newKey:loginManager:completion:)

*Instance Method*

**Availability:** macOS 15.0+

```swift
optional func keyWillRotate(for keyType: ASAuthorizationProviderExtensionKeyType, newKey: SecKey, loginManager: ASAuthorizationProviderExtensionLoginManager, completion: @escaping @Sendable (Bool) -> Void)
```
*Platforms: macOS*

```swift
optional func keyWillRotate(for keyType: ASAuthorizationProviderExtensionKeyType, newKey: SecKey, loginManager: ASAuthorizationProviderExtensionLoginManager) async -> Bool
```
*Platforms: macOS*

## Discussion

The specified keyType will rotate to a new key. The rotation is complete when the completion handler is called.  This is only called by the system for automatic key rotation.
