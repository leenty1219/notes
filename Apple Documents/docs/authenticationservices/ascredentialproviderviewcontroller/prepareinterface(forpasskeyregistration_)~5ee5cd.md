---
title: "prepareInterface(forPasskeyRegistration:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/prepareinterface(forpasskeyregistration:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/prepareinterface(forpasskeyregistration:)
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# prepareInterface(forPasskeyRegistration:)

*Instance Method*

Prepare the view controller to show user interface for registering a new passkey.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
func prepareInterface(forPasskeyRegistration registrationRequest: any ASCredentialRequest)
```

## Parameters

- `registrationRequest`: The passkey registration request.

## Discussion

The system calls this method when the user selects your extension to create a passkey. Your app and extension must declare the key [`ProvidesPasskeys`](../../bundleresources/information-property-list/nsextension/nsextensionattributes/ascredentialproviderextensioncapabilities/providespasskeys.md) with value `YES` in the [`ASCredentialProviderExtensionCapabilities`](../../bundleresources/information-property-list/nsextension/nsextensionattributes/ascredentialproviderextensioncapabilities.md) dictionaries of their information property lists to be available for the user to select. The system presents your extension’s authentication user interface before creating the passkey.

Call the context’s [`completeRegistrationRequest(using:completionHandler:)`](../ascredentialproviderextensioncontext/completeregistrationrequest(using_completionhandler_)~bc63e9.md) method with the created passkey credential. Alternatively, if an error occurs, call [`cancelRequest(withError:)`](../ascredentialproviderextensioncontext/cancelrequest(witherror_)~7a9eaf.md), using [`ASExtensionErrorDomain`](../asextensionerrordomain.md) as the error domain and an appropriate error code from [`ASExtensionError.Code`](../asextensionerror/code.md).

## See Also

### Selecting a credential

- [`prepareCredentialList(for:)`](preparecredentiallist(for_)~253dde.md) — Prepares the interface to display a list of credentials from which the user can select.
- [`prepareCredentialList(for:requestParameters:)`](preparecredentiallist(for_requestparameters_)~583744.md) — Prepares the interface to display a list of passkey and password credentials from which the user can select.
- [`prepareOneTimeCodeCredentialList(for:)`](prepareonetimecodecredentiallist(for_)~51775f.md) — Prepares the interface to display a list of one-time passcodes (OTPs) that people can select from.
- [`prepareInterfaceToProvideCredential(for:)`](prepareinterfacetoprovidecredential(for_)-68qpo~e0b921.md) — Prepare the view controller to show user interface for providing the requested credential.
- [`provideCredentialWithoutUserInteraction(for:)`](providecredentialwithoutuserinteraction(for_)-3mo23~9bc30f.md) — Attempts to provide the user-requested credential with no further user interaction.
- [`performWithoutUserInteractionIfPossible(passkeyRegistration:)`](performwithoutuserinteractionifpossible(passkeyregistration_)~e2f7bb.md) — Perform a conditional passkey registration, if possible.
- [`ASCredentialServiceIdentifier`](../ascredentialserviceidentifier.md) — An identifier representing a particular service for which the user needs a credential, like a web site.
- [`ASCredentialRequest`](../ascredentialrequest.md) — A protocol that describes a request from the user for your extension to provide a credential.
- [`ASPasswordCredentialRequest`](../aspasswordcredentialrequest.md) — A class that represents a request to supply a password credential.
- [`ASOneTimeCodeCredentialRequest`](../asonetimecodecredentialrequest.md)
- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](../asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASPasskeyCredentialRequest`](../aspasskeycredentialrequest.md) — A class that represents a request to supply a passkey credential.
- [`ASPasskeyCredentialRequestParameters`](../aspasskeycredentialrequestparameters.md) — A class that represents information about a passkey credential request.
