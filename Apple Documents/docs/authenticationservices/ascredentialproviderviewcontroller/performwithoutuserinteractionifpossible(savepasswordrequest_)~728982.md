---
title: "performWithoutUserInteractionIfPossible(savePasswordRequest:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/performwithoutuserinteractionifpossible(savepasswordrequest:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/performwithoutuserinteractionifpossible(savepasswordrequest:)
kind: method
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# performWithoutUserInteractionIfPossible(savePasswordRequest:)

*Instance Method*

Attempt to save a password credential.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
func performWithoutUserInteractionIfPossible(savePasswordRequest: ASSavePasswordRequest)
```

## Discussion

To return results, you must call  [`completeSavePasswordRequest(completionHandler:)`](../ascredentialproviderextensioncontext/completesavepasswordrequest(completionhandler_)~90eb2d.md).

> **Note**
>
> When this method is called, your extension’s view controller is not present on the screen. You can request user interaction by calling `ASCredentialProviderExtensionContext/cancelRequest(with:)`, using [`userInteractionRequired`](../asextensionerror/userinteractionrequired.md).

To indicate support for this feature, add `SupportsSavePasswordCredentials` under the `ASCredentialProviderExtensionCapabilities` dictionary.

```
Info.plist
├─ NSExtension
    ├─ NSExtensionAttributes
        ├─ ASCredentialProviderExtensionCapabilities
            ├─ SupportsSavePasswordCredentials => true
```
