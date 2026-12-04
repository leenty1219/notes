---
title: "completeSavePasswordRequest(completionHandler:)"
path: /documentation/authenticationservices/ascredentialproviderextensioncontext/completesavepasswordrequest(completionhandler:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderextensioncontext/completesavepasswordrequest(completionhandler:)
kind: method
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# completeSavePasswordRequest(completionHandler:)

*Instance Method*

Signal that a password request was successfully saved.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
func completeSavePasswordRequest(completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
func completeSavePasswordRequest() async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `completionHandler`: An optional block your extension can provide to perform any cleanup work after the system has captured the results. The expired parameter is true if the system decides to prematurely end a previous non-expiration invocation of the completion handler.

## Discussion

> **Note**
>
> You are responsible for updating the ASCredentialIdentityStore.
