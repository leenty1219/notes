---
title: "prepareInterfaceToProvideCredential(for:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/prepareinterfacetoprovidecredential(for:)-18ukb
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/prepareinterfacetoprovidecredential(for:)-18ukb
kind: method
module: Authentication Services
platforms: "iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# prepareInterfaceToProvideCredential(for:)

*Instance Method*

Prepares the interface for a user interaction, like a database login, that enables it to access and return the credential for the given identity.

**Availability:** iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
func prepareInterfaceToProvideCredential(for credentialIdentity: ASPasswordCredentialIdentity)
```

## Parameters

- `credentialIdentity`: The credential identity for which a credential should be provided.

## Discussion

The system calls this method when your extension can’t provide the requested credential without user interaction. Set up the view controller for any user interaction required to provide the requested credential. Limit user interaction to operations required for providing the requested credential, like showing an authentication UI to unlock the user’s passwords database.

Call the context’s [`completeRequest(withSelectedCredential:completionHandler:)`](../ascredentialproviderextensioncontext/completerequest(withselectedcredential_completionhandler_)~c2c817.md) to provide the credential. Alternatively, if an error occurs, call [`cancelRequest(withError:)`](../ascredentialproviderextensioncontext/cancelrequest(witherror_)~7a9eaf.md) instead and pass an error with domain [`ASExtensionErrorDomain`](../asextensionerrordomain.md) and an appropriate error code from [`ASExtensionError.Code`](../asextensionerror/code.md). For example, if your app can’t find the credential identity in the database, pass an error with code [`ASExtensionError.Code.credentialIdentityNotFound`](../asextensionerror/code/credentialidentitynotfound.md).

## See Also

### Deprecated methods

- [`provideCredentialWithoutUserInteraction(for:)`](providecredentialwithoutuserinteraction(for_)-7jlg0~410bce.md) — Attempts to provide the user-requested credential with no further user interaction. *(deprecated)*
