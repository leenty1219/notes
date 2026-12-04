---
title: "ASPasskeyCredentialRequest"
path: /documentation/authenticationservices/aspasskeycredentialrequest
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialrequest
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASPasskeyCredentialRequest

*Class*

A class that represents a request to supply a passkey credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
class ASPasskeyCredentialRequest
```

## Topics

### Creating passkey credential requests

- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](aspasskeycredentialrequest/init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-1jihy~9185a5.md) — Initializes a passkey credential request, identifying supported algorithms by number.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:)`](aspasskeycredentialrequest/init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_)-52txr~4f6425.md) — Initializes a passkey credential request, identifying supported algorithms with constants.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)`](aspasskeycredentialrequest/init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_extensioninput_)-9hsyv~277550.md) — Initializes a passkey credential request, providing additional passkey assertion data.
- [`init(credentialIdentity:clientDataHash:userVerificationPreference:supportedAlgorithms:extensionInput:)`](aspasskeycredentialrequest/init(credentialidentity_clientdatahash_userverificationpreference_supportedalgorithms_extensioninput_)-1258o~95e7d1.md) — Initializes a passkey credential request, providing additional passkey registration data.

### Viewing passkey challenge information

- [`clientDataHash`](aspasskeycredentialrequest/clientdatahash.md) — The hash of the client data for this assertion.
- [`userVerificationPreference`](aspasskeycredentialrequest/userverificationpreference.md) — The relying party’s user verification preference.
- [`supportedAlgorithms`](aspasskeycredentialrequest/supportedalgorithms-74mad.md) — A list of cryptographic signature algorithms that the relying party supports.
- [`extensionInput`](aspasskeycredentialrequest/extensioninput.md) — An input for WebAuthn extensions.
- [`ASPasskeyCredentialExtensionInput`](aspasskeycredentialextensioninput.md) — A type for WebAuthn extension inputs.

### Initializers

- [`init(coder:)`](aspasskeycredentialrequest/init(coder_)~4dd5ba.md)

### Instance Properties

- [`excludedCredentials`](aspasskeycredentialrequest/excludedcredentials.md) — A list of IDs that represent existing passkeys for the account, to prevent creation of duplicate passkeys.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASCredentialRequest`](ascredentialrequest.md) — A protocol that describes a request from the user for your extension to provide a credential.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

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
- [`ASPasskeyCredentialRequestParameters`](aspasskeycredentialrequestparameters.md) — A class that represents information about a passkey credential request.
