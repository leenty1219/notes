---
title: "ASAccountAuthenticationModificationRequest"
path: /documentation/authenticationservices/asaccountauthenticationmodificationrequest
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationrequest
kind: class
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASAccountAuthenticationModificationRequest

*Class*

A request to modify an account’s authentication properties.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
class ASAccountAuthenticationModificationRequest
```

## Overview

To initiate an account authentication modification request from your app, use either [`ASAccountAuthenticationModificationUpgradePasswordToStrongPasswordRequest`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest.md) or [`ASAccountAuthenticationModificationReplacePasswordWithSignInWithAppleRequest`](asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest.md).

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`ASAccountAuthenticationModificationReplacePasswordWithSignInWithAppleRequest`](asaccountauthenticationmodificationreplacepasswordwithsigninwithapplerequest.md) — A request to upgrade from using a password to using Sign in with Apple.
- [`ASAccountAuthenticationModificationUpgradePasswordToStrongPasswordRequest`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest.md) — A request to automatically upgrade from a weak password to a strong password.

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
- [`ASAccountAuthenticationModificationUpgradePasswordToStrongPasswordRequest`](asaccountauthenticationmodificationupgradepasswordtostrongpasswordrequest.md) — A request to automatically upgrade from a weak password to a strong password.
