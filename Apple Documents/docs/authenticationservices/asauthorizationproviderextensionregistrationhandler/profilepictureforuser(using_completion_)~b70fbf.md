---
title: "profilePictureForUser(using:completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/profilepictureforuser(using:completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/profilepictureforuser(using:completion:)
kind: method
module: Authentication Services
platforms: "macOS 26.0+"
---

# profilePictureForUser(using:completion:)

*Instance Method*

**Availability:** macOS 26.0+

```swift
optional func profilePictureForUser(using loginManager: ASAuthorizationProviderExtensionLoginManager, completion: @escaping @Sendable (Data) -> Void)
```
*Platforms: macOS*

```swift
optional func profilePictureForUser(using loginManager: ASAuthorizationProviderExtensionLoginManager) async -> Data
```
*Platforms: macOS*

## Discussion

Request the profile picture for the current user in jpeg format.
