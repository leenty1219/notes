---
title: "ASAuthorizationProvider"
path: /documentation/authenticationservices/asauthorizationprovider
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationprovider
kind: protocol
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationProvider

*Protocol*

An interface that authorization providers must implement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol ASAuthorizationProvider : NSObjectProtocol
```

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`ASAuthorizationAccountCreationProvider`](asauthorizationaccountcreationprovider.md)
- [`ASAuthorizationAppleIDProvider`](asauthorizationappleidprovider.md) — A mechanism for generating requests to authenticate users based on their Apple ID.
- [`ASAuthorizationPasswordProvider`](asauthorizationpasswordprovider.md) — A mechanism for generating requests to perform keychain credential sharing.
- [`ASAuthorizationPlatformPublicKeyCredentialProvider`](asauthorizationplatformpublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with iCloud Keychain.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialProvider`](asauthorizationsecuritykeypublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with a physical security key.
- [`ASAuthorizationSingleSignOnProvider`](asauthorizationsinglesignonprovider.md) — A mechanism for generating requests to authenticate users with third-party providers.

## See Also

### Inspecting the Provider

- [`provider`](asauthorizationrequest/provider.md) — The provider servicing the request.
