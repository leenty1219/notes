---
title: "ASAccountAuthenticationModificationController"
path: /documentation/authenticationservices/asaccountauthenticationmodificationcontroller
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationcontroller
kind: class
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASAccountAuthenticationModificationController

*Class*

An object that performs a request to modify an account’s authentication properties.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
class ASAccountAuthenticationModificationController
```

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Overview

> **Note**
>
>  This class ignores calls from Mac apps built with Mac Catalyst.

## Topics

### Initiating Security Upgrades from Your App

- [`perform(_:)`](asaccountauthenticationmodificationcontroller/perform(__)~91d546.md) — Performs a request to upgrade the authentication credentials for an account to a strong password, or to use Sign in with Apple.
- [`ASAccountAuthenticationModificationReplacePasswordWithSignInWithAppleRequest`](asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest.md) — A request to upgrade from using a password to using Sign in with Apple.
- [`ASAccountAuthenticationModificationUpgradePasswordToStrongPasswordRequest`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest.md) — A request to automatically upgrade from a weak password to a strong password.
- [`ASAccountAuthenticationModificationRequest`](asaccountauthenticationmodificationrequest.md) — A request to modify an account’s authentication properties.

### Configuring Requests

- [`presentationContextProvider`](asaccountauthenticationmodificationcontroller/presentationcontextprovider.md) — An object that provides a presentation context for the account modification request’s user interface.
- [`delegate`](asaccountauthenticationmodificationcontroller/delegate.md) — An object that receives notifications about the request’s status.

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

### Automatic security upgrades

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md) — Automatically and transparently convert accounts to Sign in with Apple or to use strong passwords for improved security.
- [`ASAccountAuthenticationModificationViewController`](asaccountauthenticationmodificationviewcontroller.md) — A view controller that can upgrade user passwords to strong passwords, or convert accounts to use Sign in with Apple.
- [`ASAccountAuthenticationModificationExtensionContext`](asaccountauthenticationmodificationextensioncontext.md) — An object that you interact with to change an account’s password or to upgrade to Sign in with Apple.
