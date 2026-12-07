---
title: "ASAuthorizationPublicKeyCredentialRegistrationRequest"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialregistrationrequest
kind: protocol
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialRegistrationRequest

*Protocol*

An interface that defines properties for a credential registration request.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
protocol ASAuthorizationPublicKeyCredentialRegistrationRequest : NSCopying, NSSecureCoding, NSObjectProtocol
```

## Topics

### Getting the properties

- [`attestationPreference`](asauthorizationpublickeycredentialregistrationrequest/attestationpreference.md) — The type of attestation you’re requesting.
- [`challenge`](asauthorizationpublickeycredentialregistrationrequest/challenge.md) — Arbitrary data that the client signs as proof of a valid registration or attestation.
- [`displayName`](asauthorizationpublickeycredentialregistrationrequest/displayname.md) — A user-visible name for the credential, such as the account’s user name.
- [`name`](asauthorizationpublickeycredentialregistrationrequest/name.md) — A user-visible name that identifies a credential.
- [`relyingPartyIdentifier`](asauthorizationpublickeycredentialregistrationrequest/relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`userID`](asauthorizationpublickeycredentialregistrationrequest/userid.md) — Data that the relying party associates with the credential.
- [`userVerificationPreference`](asauthorizationpublickeycredentialregistrationrequest/userverificationpreference.md) — A preference for whether the authenticator attempts to verify the user at the time of sign-in.

## Relationships

### Inherits From

- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest`](asauthorizationplatformpublickeycredentialregistrationrequest.md) — The object for registering a new platform public key credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationsecuritykeypublickeycredentialregistrationrequest.md) — The object for registering a new security key credential.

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
- [`ASPasskeyCredentialRequest`](aspasskeycredentialrequest.md) — A class that represents a request to supply a passkey credential.
- [`ASPasskeyCredentialRequestParameters`](aspasskeycredentialrequestparameters.md) — A class that represents information about a passkey credential request.
