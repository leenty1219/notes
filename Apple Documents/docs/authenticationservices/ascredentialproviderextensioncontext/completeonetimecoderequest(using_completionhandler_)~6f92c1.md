---
title: "completeOneTimeCodeRequest(using:completionHandler:)"
path: /documentation/authenticationservices/ascredentialproviderextensioncontext/completeonetimecoderequest(using:completionhandler:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderextensioncontext/completeonetimecoderequest(using:completionhandler:)
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# completeOneTimeCodeRequest(using:completionHandler:)

*Instance Method*

Provides the user-selected one-time passcode (OTP).

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
func completeOneTimeCodeRequest(using credential: ASOneTimeCodeCredential, completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func completeOneTimeCodeRequest(using credential: ASOneTimeCodeCredential) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `credential`: The OTP credential chosen by the person.
- `completionHandler`: Optional work that the extension performs as a background priority task after the request completes. The `expired` parameter is `YES` if the system prematurely terminates a previous non-expiration invocation of the `completionHandler`.

## Mentioned in

- [Providing one-time passcodes to AutoFill](../providing-one-time-passcodes-to-autofill.md)

## Overview

After calling this method, the system dismisses the associated view controller.

## See Also

### Providing credentials

- [`completeRequest(withSelectedCredential:completionHandler:)`](completerequest(withselectedcredential_completionhandler_)~c2c817.md) — Provides the user-selected credential.
- [`completeAssertionRequest(using:completionHandler:)`](completeassertionrequest(using_completionhandler_)~149c91.md) — Complete the passkey assertion request by providing the user-selected passkey credential.
- [`completeRegistrationRequest(using:completionHandler:)`](completeregistrationrequest(using_completionhandler_)~bc63e9.md) — Complete the registration request by providing the newly-created passkey credential.
- [`ASPasswordCredential`](../aspasswordcredential.md) — A password credential.
- [`ASPasskeyAssertionCredential`](../aspasskeyassertioncredential.md) — A passkey assertion credential.
- [`ASPasskeyRegistrationCredential`](../aspasskeyregistrationcredential.md) — A passkey registration credential.
- [`ASOneTimeCodeCredential`](../asonetimecodecredential.md) — A one-time passcode (OTP) credential.
