---
title: "ASCredentialProviderViewController"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller
kind: class
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASCredentialProviderViewController

*Class*

A view controller that a credential manager app uses to extend AutoFill.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
class ASCredentialProviderViewController
```

## Overview

To integrate a password, passkey, or one-time passcode manager app with AutoFill:

1. Add a Credential Provider Extension target to your project that subclasses [`ASCredentialProviderViewController`](ascredentialproviderviewcontroller.md). Add the [`AutoFill Credential Provider Entitlement`](../bundleresources/entitlements/com.apple.developer.authentication-services.autofill-credential-provider.md) to both the extension and its containing app.
2. Override the view controller’s [`prepareCredentialList(for:)`](ascredentialproviderviewcontroller/preparecredentiallist(for_)~253dde.md) method to prepare a view with a list of credentials that the person can choose from after opening your extension from the AutoFill suggestions list.
3. Optionally add [`ASPasswordCredentialIdentity`](aspasswordcredentialidentity.md) and [`ASPasskeyCredentialIdentity`](aspasskeycredentialidentity.md) instances to the shared [`ASCredentialIdentityStore`](ascredentialidentitystore.md) to make identities available directly in the AutoFill suggestions list. Then override the [`provideCredentialWithoutUserInteraction(for:)`](ascredentialproviderviewcontroller/providecredentialwithoutuserinteraction(for_)-3mo23~9bc30f.md) method to provide the associated credentials when the person taps a suggestion.
4. Optionally, override the [`prepareInterfaceForExtensionConfiguration()`](ascredentialproviderviewcontroller/prepareinterfaceforextensionconfiguration().md) method to specify a configuration interface that you can show when people first enable your credentials manager in Settings.

### Receiving credential updates

Apps and websites that allow sign-ins can signal updates to the operating system with the [`ASCredentialUpdater`](ascredentialupdater.md) class. The various “report” methods of [`ASCredentialUpdater`](ascredentialupdater.md) work like the “signal” methods of `PublicKeyCredential` when using WebAuthn on the web. For example, a website or app can notify credential manager apps that it updated a user name or email for a given account, allowing the manager to stay consistent with the website.

Your credential manager manager receives these updates in the “report” methods of `ASCredentialProviderViewController`. Use these calls to update your manager’s stored credential data or behavior. For example, a call to [`reportUnusedPasswordCredential(forDomain:userName:)`](ascredentialproviderviewcontroller/reportunusedpasswordcredential(fordomain_username_)~015140.md) can indicate that someone using a passkey will no longer use a password to sign in to a given domain, or that they deleted their account. In this case, the manager should stop showing the user name and password for that domain.

> **Note**
>
>  This class ignores calls from Mac apps built with Mac Catalyst.

## Topics

### Getting the extension context

- [`extensionContext`](ascredentialproviderviewcontroller/extensioncontext.md) — The context your credential provider extension uses to provide information to the system.
- [`ASCredentialProviderExtensionContext`](ascredentialproviderextensioncontext.md) — A mechanism that credential provider extensions use to communicate with the system.

### Configuring the credential provider extension

- [`prepareInterfaceForExtensionConfiguration()`](ascredentialproviderviewcontroller/prepareinterfaceforextensionconfiguration().md) — Prepares the interface to enable the user to configure the extension.
- [`ASCredentialIdentityStore`](ascredentialidentitystore.md) — A container that your extension fills to provide credentials through the QuickType bar.

### Selecting a credential

- [`prepareCredentialList(for:)`](ascredentialproviderviewcontroller/preparecredentiallist(for_)~253dde.md) — Prepares the interface to display a list of credentials from which the user can select.
- [`prepareCredentialList(for:requestParameters:)`](ascredentialproviderviewcontroller/preparecredentiallist(for_requestparameters_)~583744.md) — Prepares the interface to display a list of passkey and password credentials from which the user can select.
- [`prepareOneTimeCodeCredentialList(for:)`](ascredentialproviderviewcontroller/prepareonetimecodecredentiallist(for_)~51775f.md) — Prepares the interface to display a list of one-time passcodes (OTPs) that people can select from.
- [`prepareInterface(forPasskeyRegistration:)`](ascredentialproviderviewcontroller/prepareinterface(forpasskeyregistration_)~5ee5cd.md) — Prepare the view controller to show user interface for registering a new passkey.
- [`prepareInterfaceToProvideCredential(for:)`](ascredentialproviderviewcontroller/prepareinterfacetoprovidecredential(for_)-68qpo~e0b921.md) — Prepare the view controller to show user interface for providing the requested credential.
- [`provideCredentialWithoutUserInteraction(for:)`](ascredentialproviderviewcontroller/providecredentialwithoutuserinteraction(for_)-3mo23~9bc30f.md) — Attempts to provide the user-requested credential with no further user interaction.
- [`performWithoutUserInteractionIfPossible(passkeyRegistration:)`](ascredentialproviderviewcontroller/performwithoutuserinteractionifpossible(passkeyregistration_)~e2f7bb.md) — Perform a conditional passkey registration, if possible.
- [`ASCredentialServiceIdentifier`](ascredentialserviceidentifier.md) — An identifier representing a particular service for which the user needs a credential, like a web site.
- [`ASCredentialRequest`](ascredentialrequest.md) — A protocol that describes a request from the user for your extension to provide a credential.
- [`ASPasswordCredentialRequest`](aspasswordcredentialrequest.md) — A class that represents a request to supply a password credential.
- [`ASOneTimeCodeCredentialRequest`](asonetimecodecredentialrequest.md)
- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASPasskeyCredentialRequest`](aspasskeycredentialrequest.md) — A class that represents a request to supply a passkey credential.
- [`ASPasskeyCredentialRequestParameters`](aspasskeycredentialrequestparameters.md) — A class that represents information about a passkey credential request.

### Providing text to AutoFill

- [`prepareInterfaceForUserChoosingTextToInsert()`](ascredentialproviderviewcontroller/prepareinterfaceforuserchoosingtexttoinsert().md) — Prepare the view controller to show a list of all insertable text with user selectable fields.

### Recognizing errors

- [`ASExtensionError`](asextensionerror.md) — A credential provider extension error.
- [`ASExtensionErrorDomain`](asextensionerrordomain.md) — The domain for a credential provider extension error.
- [`ASExtensionError.Code`](asextensionerror/code.md) — The codes for a credential provider extension error.

### Accessing settings

- [`ASSettingsHelper`](assettingshelper.md) — A class that opens Settings and navigates to the settings for configuring credential providers.

### Receiving credential updates

- [`reportAllAcceptedPublicKeyCredentials(forRelyingParty:userHandle:acceptedCredentialIDs:)`](ascredentialproviderviewcontroller/reportallacceptedpublickeycredentials(forrelyingparty_userhandle_acceptedcredentialids_)~1da2ba.md) — Receives a report from the system that a relying party sent a snapshot of all accepted credentials for an account.
- [`reportPublicKeyCredentialUpdate(forRelyingParty:userHandle:newName:)`](ascredentialproviderviewcontroller/reportpublickeycredentialupdate(forrelyingparty_userhandle_newname_)~5bb6c1.md) — Receives a report from the system that a relying party indicated that a passkey’s user name updated.
- [`reportUnknownPublicKeyCredential(forRelyingParty:credentialID:)`](ascredentialproviderviewcontroller/reportunknownpublickeycredential(forrelyingparty_credentialid_)~3b97ed.md) — Receives a report from the system that a relying party indicated a passkey credential is invalid.
- [`reportUnusedPasswordCredential(forDomain:userName:)`](ascredentialproviderviewcontroller/reportunusedpasswordcredential(fordomain_username_)~015140.md) — Receives a report from the system that a relying party indicatd that a password credential isn’t needed anymore for a given user name.

### Deprecated methods

- [`provideCredentialWithoutUserInteraction(for:)`](ascredentialproviderviewcontroller/providecredentialwithoutuserinteraction(for_)-7jlg0~410bce.md) — Attempts to provide the user-requested credential with no further user interaction. *(deprecated)*
- [`prepareInterfaceToProvideCredential(for:)`](ascredentialproviderviewcontroller/prepareinterfacetoprovidecredential(for_)-18ukb~dae892.md) — Prepares the interface for a user interaction, like a database login, that enables it to access and return the credential for the given identity. *(deprecated)*

### Instance Methods

- [`performWithoutUserInteraction(generatePasswordsRequest:)`](ascredentialproviderviewcontroller/performwithoutuserinteraction(generatepasswordsrequest_)~167749.md) — Attempt to generate passwords based on developer-specified rules.
- [`performWithoutUserInteractionIfPossible(savePasswordRequest:)`](ascredentialproviderviewcontroller/performwithoutuserinteractionifpossible(savepasswordrequest_)~728982.md) — Attempt to save a password credential.
- [`prepareInterface(for:)`](ascredentialproviderviewcontroller/prepareinterface(for_)-69elg~9d76ef.md) — Prepares the interface to display a prompt to save a password credential.
- [`prepareInterface(for:)`](ascredentialproviderviewcontroller/prepareinterface(for_)-7ideq~8f5a4a.md) — Prepares the interface to display a prompt to generate passwords based on developer-specified rules.

## Relationships

### Inherits From

- [`NSViewController`](../appkit/nsviewcontroller.md) — A controller that manages a view, typically loaded from a nib file.
- [`UIViewController`](../uikit/uiviewcontroller.md) — An object that manages a view hierarchy for your UIKit app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSEditor`](../appkit/nseditor.md)
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSeguePerforming`](../appkit/nssegueperforming.md) — A set of methods that support the mediation of a custom segue.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.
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

### AutoFill credentials

- [Providing one-time passcodes to AutoFill](providing-one-time-passcodes-to-autofill.md) — Help people efficiently perform multifactor authentication.
- [`AutoFill Credential Provider Entitlement`](../bundleresources/entitlements/com.apple.developer.authentication-services.autofill-credential-provider.md) — A Boolean value that indicates whether the app may, with user permission, provide user names and passwords for AutoFill in Safari and other apps.
