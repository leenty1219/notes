---
title: "ASAuthorizationProviderExtensionLoginManager"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager
kind: class
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionLoginManager

*Class*

An interface to maintain platform single sign-on (SSO) during authentication and registration.

**Availability:** macOS 13.0+

```swift
class ASAuthorizationProviderExtensionLoginManager
```

## Mentioned in

- [Configuring authentication with the identity provider (IdP)](configuring-authentication-with-the-identity-provider-idp.md)

## Overview

Use this class to perform registration and authentication tasks, and to repair registrations.

## Topics

### Performing registration

- [`loginUserName`](asauthorizationproviderextensionloginmanager/loginusername.md) — The user name to use when authenticating with the identity provider. *(deprecated)*
- [`registrationToken`](asauthorizationproviderextensionloginmanager/registrationtoken.md) — The device registration token from the mobile device management profile.
- [`presentRegistrationViewController(completion:)`](asauthorizationproviderextensionloginmanager/presentregistrationviewcontroller(completion_)~2ca532.md) — Requests platform single sign-on to show the extension’s view controller to the user.
- [`saveCertificate(_:keyType:)`](asauthorizationproviderextensionloginmanager/savecertificate(__keytype_)~ae5fac.md) — Saves the provided certificate for the key type.
- [`saveLoginConfiguration(_:)`](asauthorizationproviderextensionloginmanager/saveloginconfiguration(__)~98cd83.md) — Saves or replaces the login configuration.

### Performing authentication

- [`ASAuthorizationProviderExtensionKeyType`](asauthorizationproviderextensionkeytype.md) — The key types for platform single sign-on.
- [`isDeviceRegistered`](asauthorizationproviderextensionloginmanager/isdeviceregistered.md) — A Boolean value that indicates whether the device completes registration.
- [`isUserRegistered`](asauthorizationproviderextensionloginmanager/isuserregistered.md) — A Boolean value that indicates whether the user completes registration.
- [`loginConfiguration`](asauthorizationproviderextensionloginmanager/loginconfiguration.md) — The current login configuration for the extension.
- [`ssoTokens`](asauthorizationproviderextensionloginmanager/ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`identity(for:)`](asauthorizationproviderextensionloginmanager/identity(for_)~dab189.md) — Retrieves the identity for the specified platform single sign-on key type.
- [`key(for:)`](asauthorizationproviderextensionloginmanager/key(for_)~2b798b.md) — Retrieves the key for the specified platform single sign-on key type.
- [`userNeedsReauthentication(completion:)`](asauthorizationproviderextensionloginmanager/userneedsreauthentication(completion_)~c5135c.md) — Requests platform single sign-on to reauthenticate the current user.

### Repairing registrations

- [`userRegistrationsNeedsRepair()`](asauthorizationproviderextensionloginmanager/userregistrationsneedsrepair().md) — Invokes the user registration to run again so the current user can repair it.
- [`deviceRegistrationsNeedsRepair()`](asauthorizationproviderextensionloginmanager/deviceregistrationsneedsrepair().md) — Invokes the device registration to run again so the current user can repair it.
- [`resetKeys()`](asauthorizationproviderextensionloginmanager/resetkeys().md) — Creates new encryption, signing, and Secure Enclave keys.

### Instance Properties

- [`extensionData`](asauthorizationproviderextensionloginmanager/extensiondata.md)
- [`userLoginConfiguration`](asauthorizationproviderextensionloginmanager/userloginconfiguration.md)
- [`authenticationMethod`](asauthorizationproviderextensionloginmanager/authenticationmethod.md)

### Instance Methods

- [`decryptionKeysNeedRepair()`](asauthorizationproviderextensionloginmanager/decryptionkeysneedrepair().md)
- [`resetDeviceKeys()`](asauthorizationproviderextensionloginmanager/resetdevicekeys().md)
- [`resetUserSecureEnclaveKey()`](asauthorizationproviderextensionloginmanager/resetusersecureenclavekey().md)
- [`saveUserLoginConfiguration(_:)`](asauthorizationproviderextensionloginmanager/saveuserloginconfiguration(__)~98430b.md)
- [`attestKey(ofType:clientDataHash:)`](asauthorizationproviderextensionloginmanager/attestkey(oftype_clientdatahash_)~6f33f1.md)
- [`attestPendingKey(ofType:clientDataHash:)`](asauthorizationproviderextensionloginmanager/attestpendingkey(oftype_clientdatahash_)~ee2025.md)
- [`beginKeyRotation(_:)`](asauthorizationproviderextensionloginmanager/beginkeyrotation(__)~394424.md)
- [`completeKeyRotation(_:)`](asauthorizationproviderextensionloginmanager/completekeyrotation(__)~911e14.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Configuration

- [Configuring authentication with the identity provider (IdP)](configuring-authentication-with-the-identity-provider-idp.md) — Specify how Platform SSO authenticates with the identity provider.
- [Interpreting Platform Single Sign-on authorization scopes](interpreting-platform-single-sign-on-authorization-scopes.md) — Use authorization scopes to apply authentication policies.
- [`ASAuthorizationProviderExtensionLoginConfiguration`](asauthorizationproviderextensionloginconfiguration.md) — An interface for configuring platform single sign-on.
