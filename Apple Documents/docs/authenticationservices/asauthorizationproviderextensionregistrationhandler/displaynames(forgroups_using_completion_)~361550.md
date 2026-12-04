---
title: "displayNames(forGroups:using:completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/displaynames(forgroups:using:completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/displaynames(forgroups:using:completion:)
kind: method
module: Authentication Services
platforms: "macOS 26.0+"
---

# displayNames(forGroups:using:completion:)

*Instance Method*

**Availability:** macOS 26.0+

```swift
optional func displayNames(forGroups groups: [String], using loginManager: ASAuthorizationProviderExtensionLoginManager, completion: @escaping @Sendable ([String : String]) -> Void)
```
*Platforms: macOS*

```swift
optional func displayNames(forGroups groups: [String], using loginManager: ASAuthorizationProviderExtensionLoginManager) async -> [String : String]
```
*Platforms: macOS*

## Discussion

Request the display names for the supplied group identifiers.  The completion key is the identifier and the value is the display name.
