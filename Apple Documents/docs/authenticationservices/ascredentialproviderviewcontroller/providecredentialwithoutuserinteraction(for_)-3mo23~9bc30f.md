---
title: "provideCredentialWithoutUserInteraction(for:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/providecredentialwithoutuserinteraction(for:)-3mo23
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/providecredentialwithoutuserinteraction(for:)-3mo23
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# provideCredentialWithoutUserInteraction(for:)

*Instance Method*

Attempts to provide the user-requested credential with no further user interaction.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
func provideCredentialWithoutUserInteraction(for credentialRequest: any ASCredentialRequest)
```

## Parameters

- `credentialRequest`: The credential request.

## Mentioned in

- [Providing one-time passcodes to AutoFill](../providing-one-time-passcodes-to-autofill.md)

## Discussion

After the person selects a credential identity, the system creates a credential request. The contents of the request depend on the type of credential requested. If the person requests a password or one-time passcode (OTP), the credential request (a [`ASPasswordCredentialRequest`](../aspasswordcredentialrequest.md) or [`ASOneTimeCodeCredentialRequest`](../asonetimecodecredentialrequest.md)) contains a credential identity. If the person requests a passkey, the [`ASPasskeyCredentialRequest`](../aspasskeycredentialrequest.md) also contains information about the passkey assertion challenge.

The system calls [`provideCredentialWithoutUserInteraction(for:)`](providecredentialwithoutuserinteraction(for_)-3mo23~9bc30f.md) to enhance the user experience. If your credential provider extension can provide the credential without user interaction, call the relevant completion method on the extension context. For password credential requests, call [`completeRequest(withSelectedCredential:completionHandler:)`](../ascredentialproviderextensioncontext/completerequest(withselectedcredential_completionhandler_)~c2c817.md). For passkey credential requests, call [`completeAssertionRequest(using:completionHandler:)`](../ascredentialproviderextensioncontext/completeassertionrequest(using_completionhandler_)~149c91.md). For OTP requests, call [`completeOneTimeCodeRequest(using:completionHandler:)`](../ascredentialproviderextensioncontext/completeonetimecoderequest(using_completionhandler_)~6f92c1.md).

If your extension requires user interaction to provide the credential, like when someone needs to unlock their credentials database, call [`cancelRequest(withError:)`](../ascredentialproviderextensioncontext/cancelrequest(witherror_)~7a9eaf.md). Use the error domain [`ASExtensionErrorDomain`](../asextensionerrordomain.md), and the code [`ASExtensionError.Code.userInteractionRequired`](../asextensionerror/code/userinteractionrequired.md).

If an error occurs, call [`cancelRequest(withError:)`](../ascredentialproviderextensioncontext/cancelrequest(witherror_)~7a9eaf.md) using the error domain [`ASExtensionErrorDomain`](../asextensionerrordomain.md) and an appropriate code from [`ASExtensionError.Code`](../asextensionerror/code.md).

As your view controller isn’t presented while the system calls this method, don’t show or use any user interface from this method.

## See Also

### Selecting a credential

- [`prepareCredentialList(for:)`](preparecredentiallist(for_)~253dde.md) — Prepares the interface to display a list of credentials from which the user can select.
- [`prepareCredentialList(for:requestParameters:)`](preparecredentiallist(for_requestparameters_)~583744.md) — Prepares the interface to display a list of passkey and password credentials from which the user can select.
- [`prepareOneTimeCodeCredentialList(for:)`](prepareonetimecodecredentiallist(for_)~51775f.md) — Prepares the interface to display a list of one-time passcodes (OTPs) that people can select from.
- [`prepareInterface(forPasskeyRegistration:)`](prepareinterface(forpasskeyregistration_)~5ee5cd.md) — Prepare the view controller to show user interface for registering a new passkey.
- [`prepareInterfaceToProvideCredential(for:)`](prepareinterfacetoprovidecredential(for_)-68qpo~e0b921.md) — Prepare the view controller to show user interface for providing the requested credential.
- [`performWithoutUserInteractionIfPossible(passkeyRegistration:)`](performwithoutuserinteractionifpossible(passkeyregistration_)~e2f7bb.md) — Perform a conditional passkey registration, if possible.
- [`ASCredentialServiceIdentifier`](../ascredentialserviceidentifier.md) — An identifier representing a particular service for which the user needs a credential, like a web site.
- [`ASCredentialRequest`](../ascredentialrequest.md) — A protocol that describes a request from the user for your extension to provide a credential.
- [`ASPasswordCredentialRequest`](../aspasswordcredentialrequest.md) — A class that represents a request to supply a password credential.
- [`ASOneTimeCodeCredentialRequest`](../asonetimecodecredentialrequest.md)
- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](../asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASPasskeyCredentialRequest`](../aspasskeycredentialrequest.md) — A class that represents a request to supply a passkey credential.
- [`ASPasskeyCredentialRequestParameters`](../aspasskeycredentialrequestparameters.md) — A class that represents information about a passkey credential request.
