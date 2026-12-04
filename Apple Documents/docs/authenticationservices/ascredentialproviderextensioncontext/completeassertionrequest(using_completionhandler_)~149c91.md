---
title: "completeAssertionRequest(using:completionHandler:)"
path: /documentation/authenticationservices/ascredentialproviderextensioncontext/completeassertionrequest(using:completionhandler:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderextensioncontext/completeassertionrequest(using:completionhandler:)
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# completeAssertionRequest(using:completionHandler:)

*Instance Method*

Complete the passkey assertion request by providing the user-selected passkey credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
func completeAssertionRequest(using credential: ASPasskeyAssertionCredential, completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func completeAssertionRequest(using credential: ASPasskeyAssertionCredential) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `credential`: The credential that the user selected.
- `completionHandler`: An optional block your extension can provide to perform any cleanup work after the system has used the credential. The expired parameter is [`true`](../../swift/true.md) if the system decides to prematurely end a previous non-expiration invocation of the completion handler.

## Discussion

The synchronous version of this method calls its completion handler with [`background`](../../dispatch/dispatchqos/background.md) priority.

## See Also

### Providing credentials

- [`completeRequest(withSelectedCredential:completionHandler:)`](completerequest(withselectedcredential_completionhandler_)~c2c817.md) — Provides the user-selected credential.
- [`completeRegistrationRequest(using:completionHandler:)`](completeregistrationrequest(using_completionhandler_)~bc63e9.md) — Complete the registration request by providing the newly-created passkey credential.
- [`completeOneTimeCodeRequest(using:completionHandler:)`](completeonetimecoderequest(using_completionhandler_)~6f92c1.md) — Provides the user-selected one-time passcode (OTP).
- [`ASPasswordCredential`](../aspasswordcredential.md) — A password credential.
- [`ASPasskeyAssertionCredential`](../aspasskeyassertioncredential.md) — A passkey assertion credential.
- [`ASPasskeyRegistrationCredential`](../aspasskeyregistrationcredential.md) — A passkey registration credential.
- [`ASOneTimeCodeCredential`](../asonetimecodecredential.md) — A one-time passcode (OTP) credential.
