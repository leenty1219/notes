---
title: "provideCredentialWithoutUserInteraction(for:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/providecredentialwithoutuserinteraction(for:)-7jlg0
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/providecredentialwithoutuserinteraction(for:)-7jlg0
kind: method
module: Authentication Services
platforms: "iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# provideCredentialWithoutUserInteraction(for:)

*Instance Method*

Attempts to provide the user-requested credential with no further user interaction.

**Availability:** iOS 12.0+ (deprecated 17.0), iPadOS 12.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
func provideCredentialWithoutUserInteraction(for credentialIdentity: ASPasswordCredentialIdentity)
```

## Parameters

- `credentialIdentity`: The credential identity for which a credential should be provided.

## Discussion

When the user selects a credential identity from the QuickType bar, the system calls the [`provideCredentialWithoutUserInteraction(for:)`](providecredentialwithoutuserinteraction(for_)-7jlg0~410bce.md) method to ask your extension to provide the corresponding credential.

Call the context’s [`completeRequest(withSelectedCredential:completionHandler:)`](../ascredentialproviderextensioncontext/completerequest(withselectedcredential_completionhandler_)~c2c817.md) method to provide the credential if the extension can do so without further user interaction. If not—for example, because the user must first unlock a password database—call the [`cancelRequest(withError:)`](../ascredentialproviderextensioncontext/cancelrequest(witherror_)~7a9eaf.md) method instead using an error with domain [`ASExtensionErrorDomain`](../asextensionerrordomain.md) and code [`userInteractionRequired`](../asextensionerror/userinteractionrequired.md). In turn, the system calls your [`prepareInterfaceToProvideCredential(for:)`](prepareinterfacetoprovidecredential(for_)-18ukb~dae892.md) method to give your extension a chance to present an interface to handle the needed user interaction.

You can alternatively call the cancel method to indicate other error conditions using one of the codes in [`ASExtensionError.Code`](../asextensionerror/code.md).

> **Note**
>
>  When the system calls this method, your extension’s view controller isn’t showing. Don’t attempt to perform any user interaction from this method.

## See Also

### Deprecated methods

- [`prepareInterfaceToProvideCredential(for:)`](prepareinterfacetoprovidecredential(for_)-18ukb~dae892.md) — Prepares the interface for a user interaction, like a database login, that enables it to access and return the credential for the given identity. *(deprecated)*
