---
title: "ASAccountAuthenticationModificationViewController"
path: /documentation/authenticationservices/asaccountauthenticationmodificationviewcontroller
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationviewcontroller
kind: class
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASAccountAuthenticationModificationViewController

*Class*

A view controller that can upgrade user passwords to strong passwords, or convert accounts to use Sign in with Apple.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
class ASAccountAuthenticationModificationViewController
```

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Overview

Adding an account modification extension lets your app seamlessly upgrade user passwords to strong passwords, or convert from using passwords to using Sign in with Apple. The entire process can be automatic, requiring no user interaction, or you can include interactions, such as two-factor authentication confirmation.

> **Note**
>
>  This class ignores calls from Mac apps built with Mac Catalyst.

## Topics

### Upgrading to Sign in with Apple

- [`convertAccountToSignInWithAppleWithoutUserInteraction(for:existingCredential:userInfo:)`](asaccountauthenticationmodificationviewcontroller/convertaccounttosigninwithapplewithoutuserinteraction(for_existingcredential_userinfo_)~02958f.md) — Converts an account’s authentication mechanism from using passwords to using Sign in with Apple.
- [`prepareInterfaceToConvertAccountToSignInWithApple(for:existingCredential:userInfo:)`](asaccountauthenticationmodificationviewcontroller/prepareinterfacetoconvertaccounttosigninwithapple(for_existingcredential_userinfo_)~31da9d.md) — Prepares the view controller’s interface that displays when converting an account that uses password authentication to use Sign in with Apple.
- [`ASAccountAuthenticationModificationSupportsUpgradeToSignInWithApple`](../bundleresources/information-property-list/nsextension/asaccountauthenticationmodificationsupportsupgradetosigninwithapple.md) — A Boolean value that indicates whether the extension supports upgrading from using password authentication to using Sign in with Apple.

### Upgrading to Strong Passwords

- [`changePasswordWithoutUserInteraction(for:existingCredential:newPassword:userInfo:)`](asaccountauthenticationmodificationviewcontroller/changepasswordwithoutuserinteraction(for_existingcredential_newpassword_userinfo_)~828029.md) — Upgrades a user’s weak password to a strong password.
- [`prepareInterfaceToChangePassword(for:existingCredential:newPassword:userInfo:)`](asaccountauthenticationmodificationviewcontroller/prepareinterfacetochangepassword(for_existingcredential_newpassword_userinfo_)~baaaa1.md) — Prepares the view controller’s interface that displays when upgrading from a weak password to a strong password.
- [`ASAccountAuthenticationModificationSupportsStrongPasswordChange`](../bundleresources/information-property-list/nsextension/asaccountauthenticationmodificationsupportsstrongpasswordchange.md) — A Boolean value that indicates whether the extension supports upgrading a user’s password to a strong password.
- [`ASAccountAuthenticationModificationPasswordGenerationRequirements`](../bundleresources/information-property-list/nsextension/asaccountauthenticationmodificationpasswordgenerationrequirements.md) — The rules the system satisfies when generating a strong password for your extension during an automatic upgrade.
- [`ASAccountAuthenticationModificationOptOutOfSecurityPromptsOnSignIn`](../bundleresources/information-property-list/asaccountauthenticationmodificationoptoutofsecuritypromptsonsignin.md) — A Boolean value that indicates the system shouldn’t show security recommendation prompts when users sign in using the app.

### Handling Modification Requests

- [`cancelRequest()`](asaccountauthenticationmodificationviewcontroller/cancelrequest().md) — Cancels a request that the user initiated.
- [`ASAccountAuthenticationModificationControllerDelegate`](asaccountauthenticationmodificationcontrollerdelegate.md) — An interface you implement for receiving success and failure statuses about modification of an account’s authentication properties.
- [`ASAccountAuthenticationModificationControllerPresentationContextProviding`](asaccountauthenticationmodificationcontrollerpresentationcontextproviding.md) — An interface you implement to coordinate presentation of the user interface when modifying an account’s authentication properties.

### Getting the Extension Context

- [`extensionContext`](asaccountauthenticationmodificationviewcontroller/extensioncontext.md) — The context your account authentication modification extension uses to provide information to the system.

## Relationships

### Inherits From

- [`UIViewController`](../uikit/uiviewcontroller.md) — An object that manages a view hierarchy for your UIKit app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UIContentContainer`](../uikit/uicontentcontainer.md) — A set of methods for adapting the contents of your view controllers to size and trait changes.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIPasteConfigurationSupporting`](../uikit/uipasteconfigurationsupporting.md) — The interface that determines whether a responder object supports paste configuration.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UIStateRestoring`](../uikit/uistaterestoring.md) — Methods for adding objects to your state restoration archives.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.

## See Also

### Automatic security upgrades

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md) — Automatically and transparently convert accounts to Sign in with Apple or to use strong passwords for improved security.
- [`ASAccountAuthenticationModificationController`](asaccountauthenticationmodificationcontroller.md) — An object that performs a request to modify an account’s authentication properties.
- [`ASAccountAuthenticationModificationExtensionContext`](asaccountauthenticationmodificationextensioncontext.md) — An object that you interact with to change an account’s password or to upgrade to Sign in with Apple.
