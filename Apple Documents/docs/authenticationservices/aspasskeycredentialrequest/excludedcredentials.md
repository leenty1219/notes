---
title: "excludedCredentials"
path: /documentation/authenticationservices/aspasskeycredentialrequest/excludedcredentials
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest/excludedcredentials
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# excludedCredentials

*Instance Property*

A list of IDs that represent existing passkeys for the account, to prevent creation of duplicate passkeys.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var excludedCredentials: [ASAuthorizationPlatformPublicKeyCredentialDescriptor]? { get }
```

## Discussion

This value corresponds to the WebAuthn parameter `excludeCredentials`.
