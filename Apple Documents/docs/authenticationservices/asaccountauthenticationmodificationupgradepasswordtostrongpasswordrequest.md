---
title: "ASAccountAuthenticationModificationUpgradePasswordToStrongPasswordRequest"
path: /documentation/authenticationservices/asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest
kind: class
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASAccountAuthenticationModificationUpgradePasswordToStrongPasswordRequest

*Class*

A request to automatically upgrade from a weak password to a strong password.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
class ASAccountAuthenticationModificationUpgradePasswordToStrongPasswordRequest
```

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Overview

Your app uses this class to initiate an upgrade from a weak password to a strong system-generated one. After creating the request, your app initiates the upgrade process by instantiating an [`ASAccountAuthenticationModificationController`](asaccountauthenticationmodificationcontroller.md) object and calling [`perform(_:)`](asaccountauthenticationmodificationcontroller/perform(__)~91d546.md) on it. The system invokes your authentication modification extension to complete the upgrade.

For details about how to enforce requirements on the password, such as minimum length or requiring both letters and numbers, see [`ASAccountAuthenticationModificationPasswordGenerationRequirements`](../bundleresources/information-property-list/nsextension/asaccountauthenticationmodificationpasswordgenerationrequirements.md).

## Topics

### Creating Upgrade Requests in Your App

- [`init(user:serviceIdentifier:userInfo:)`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/init(user_serviceidentifier_userinfo_)~62799d.md) — Creates a request to upgrade from using a weak password to using a strong system-generated password.
- [`user`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/user.md) — The user name of the account to upgrade.
- [`serviceIdentifier`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/serviceidentifier.md) — An identifier that represents a particular service that the user needs a credential for, like a web site.
- [`userInfo`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest/userinfo.md) — A dictionary that contains values to pass to your account modification extension.

## Relationships

### Inherits From

- [`ASAccountAuthenticationModificationRequest`](asaccountauthenticationmodificationrequest.md) — A request to modify an account’s authentication properties.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Initiating Security Upgrades from Your App

- [`perform(_:)`](asaccountauthenticationmodificationcontroller/perform(__)~91d546.md) — Performs a request to upgrade the authentication credentials for an account to a strong password, or to use Sign in with Apple.
- [`ASAccountAuthenticationModificationReplacePasswordWithSignInWithAppleRequest`](asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest.md) — A request to upgrade from using a password to using Sign in with Apple.
- [`ASAccountAuthenticationModificationRequest`](asaccountauthenticationmodificationrequest.md) — A request to modify an account’s authentication properties.
