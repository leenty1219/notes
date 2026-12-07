---
title: "prepareInterfaceToProvideCredential(for:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/prepareinterfacetoprovidecredential(for:)-68qpo
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/prepareinterfacetoprovidecredential(for:)-68qpo
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# prepareInterfaceToProvideCredential(for:)

*Instance Method*

Prepare the view controller to show user interface for providing the requested credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
func prepareInterfaceToProvideCredential(for credentialRequest: any ASCredentialRequest)
```

## Parameters

- `credentialRequest`: The credential request.

## Mentioned in

- [Providing one-time passcodes to AutoFill](../providing-one-time-passcodes-to-autofill.md)

## Discussion

The system calls this method when your extension can’t supply the requested credential without user interaction. Limit user interaction to operations required for providing the requested credential, like showing an authentication UI to unlock the person’s passwords database.

Call the appropriate completion method on the extension context to provide the credential. For password credentials, call [`completeRequest(withSelectedCredential:completionHandler:)`](../ascredentialproviderextensioncontext/completerequest(withselectedcredential_completionhandler_)~c2c817.md). For passkey credentials, call [`completeAssertionRequest(using:completionHandler:)`](../ascredentialproviderextensioncontext/completeassertionrequest(using_completionhandler_)~149c91.md). For one-time passcodes, call [`completeOneTimeCodeRequest(using:completionHandler:)`](../ascredentialproviderextensioncontext/completeonetimecoderequest(using_completionhandler_)~6f92c1.md).

Alternatively, if an error occurs, call [`cancelRequest(withError:)`](../ascredentialproviderextensioncontext/cancelrequest(witherror_)~7a9eaf.md) instead and pass an error with domain [`ASExtensionErrorDomain`](../asextensionerrordomain.md) and an appropriate error code from [`ASExtensionError.Code`](../asextensionerror/code.md). For example, if your app can’t find the credential identity in the database, pass an error with code [`ASExtensionError.Code.credentialIdentityNotFound`](../asextensionerror/code/credentialidentitynotfound.md).

## See Also

### Selecting a credential

- [`prepareCredentialList(for:)`](preparecredentiallist(for_)~253dde.md) — Prepares the interface to display a list of credentials from which the user can select.
- [`prepareCredentialList(for:requestParameters:)`](preparecredentiallist(for_requestparameters_)~583744.md) — Prepares the interface to display a list of passkey and password credentials from which the user can select.
- [`prepareOneTimeCodeCredentialList(for:)`](prepareonetimecodecredentiallist(for_)~51775f.md) — Prepares the interface to display a list of one-time passcodes (OTPs) that people can select from.
- [`prepareInterface(forPasskeyRegistration:)`](prepareinterface(forpasskeyregistration_)~5ee5cd.md) — Prepare the view controller to show user interface for registering a new passkey.
- [`provideCredentialWithoutUserInteraction(for:)`](providecredentialwithoutuserinteraction(for_)-3mo23~9bc30f.md) — Attempts to provide the user-requested credential with no further user interaction.
- [`performWithoutUserInteractionIfPossible(passkeyRegistration:)`](performwithoutuserinteractionifpossible(passkeyregistration_)~e2f7bb.md) — Perform a conditional passkey registration, if possible.
- [`ASCredentialServiceIdentifier`](../ascredentialserviceidentifier.md) — An identifier representing a particular service for which the user needs a credential, like a web site.
- [`ASCredentialRequest`](../ascredentialrequest.md) — A protocol that describes a request from the user for your extension to provide a credential.
- [`ASPasswordCredentialRequest`](../aspasswordcredentialrequest.md) — A class that represents a request to supply a password credential.
- [`ASOneTimeCodeCredentialRequest`](../asonetimecodecredentialrequest.md)
- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](../asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASPasskeyCredentialRequest`](../aspasskeycredentialrequest.md) — A class that represents a request to supply a passkey credential.
- [`ASPasskeyCredentialRequestParameters`](../aspasskeycredentialrequestparameters.md) — A class that represents information about a passkey credential request.
