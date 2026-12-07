---
title: "ASAuthorizationProviderExtensionKeyType"
path: /documentation/authenticationservices/asauthorizationproviderextensionkeytype
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionkeytype
kind: enum
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionKeyType

*Enumeration*

The key types for platform single sign-on.

**Availability:** macOS 13.0+

```swift
enum ASAuthorizationProviderExtensionKeyType
```

## Topics

### Identifying the key types

- [`ASAuthorizationProviderExtensionKeyType.userDeviceEncryption`](asauthorizationproviderextensionkeytype/userdeviceencryption.md) — The user device encryption key.
- [`ASAuthorizationProviderExtensionKeyType.userDeviceSigning`](asauthorizationproviderextensionkeytype/userdevicesigning.md) — The user device signing key.
- [`ASAuthorizationProviderExtensionKeyType.userSecureEnclaveKey`](asauthorizationproviderextensionkeytype/usersecureenclavekey.md) — The user Secure Enclave key.

### Enumeration Cases

- [`ASAuthorizationProviderExtensionKeyType.currentDeviceEncryption`](asauthorizationproviderextensionkeytype/currentdeviceencryption.md)
- [`ASAuthorizationProviderExtensionKeyType.currentDeviceSigning`](asauthorizationproviderextensionkeytype/currentdevicesigning.md)
- [`ASAuthorizationProviderExtensionKeyType.sharedDeviceEncryption`](asauthorizationproviderextensionkeytype/shareddeviceencryption.md)
- [`ASAuthorizationProviderExtensionKeyType.sharedDeviceSigning`](asauthorizationproviderextensionkeytype/shareddevicesigning.md)
- [`ASAuthorizationProviderExtensionKeyType.userSmartCard`](asauthorizationproviderextensionkeytype/usersmartcard.md)

### Initializers

- [`init(rawValue:)`](asauthorizationproviderextensionkeytype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing authentication

- [`isDeviceRegistered`](asauthorizationproviderextensionloginmanager/isdeviceregistered.md) — A Boolean value that indicates whether the device completes registration.
- [`isUserRegistered`](asauthorizationproviderextensionloginmanager/isuserregistered.md) — A Boolean value that indicates whether the user completes registration.
- [`loginConfiguration`](asauthorizationproviderextensionloginmanager/loginconfiguration.md) — The current login configuration for the extension.
- [`ssoTokens`](asauthorizationproviderextensionloginmanager/ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`identity(for:)`](asauthorizationproviderextensionloginmanager/identity(for_)~dab189.md) — Retrieves the identity for the specified platform single sign-on key type.
- [`key(for:)`](asauthorizationproviderextensionloginmanager/key(for_)~2b798b.md) — Retrieves the key for the specified platform single sign-on key type.
- [`userNeedsReauthentication(completion:)`](asauthorizationproviderextensionloginmanager/userneedsreauthentication(completion_)~c5135c.md) — Requests platform single sign-on to reauthenticate the current user.
