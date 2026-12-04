---
title: "completeRequest(withSelectedCredential:completionHandler:)"
path: /documentation/authenticationservices/ascredentialproviderextensioncontext/completerequest(withselectedcredential:completionhandler:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderextensioncontext/completerequest(withselectedcredential:completionhandler:)
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# completeRequest(withSelectedCredential:completionHandler:)

*Instance Method*

Provides the user-selected credential.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func completeRequest(withSelectedCredential credential: ASPasswordCredential, completionHandler: ((Bool) -> Void)? = nil)
```

## Parameters

- `credential`: The credential that the user selected.
- `completionHandler`: Optional work that the extension performs as a background priority task after the request completes. The `expired` parameter is `YES` if the system prematurely terminates a previous non-expiration invocation of the `completionHandler`.

## Discussion

After calling this method, the system dismisses the associated view controller.

## See Also

### Providing credentials

- [`completeAssertionRequest(using:completionHandler:)`](completeassertionrequest(using_completionhandler_)~149c91.md) — Complete the passkey assertion request by providing the user-selected passkey credential.
- [`completeRegistrationRequest(using:completionHandler:)`](completeregistrationrequest(using_completionhandler_)~bc63e9.md) — Complete the registration request by providing the newly-created passkey credential.
- [`completeOneTimeCodeRequest(using:completionHandler:)`](completeonetimecoderequest(using_completionhandler_)~6f92c1.md) — Provides the user-selected one-time passcode (OTP).
- [`ASPasswordCredential`](../aspasswordcredential.md) — A password credential.
- [`ASPasskeyAssertionCredential`](../aspasskeyassertioncredential.md) — A passkey assertion credential.
- [`ASPasskeyRegistrationCredential`](../aspasskeyregistrationcredential.md) — A passkey registration credential.
- [`ASOneTimeCodeCredential`](../asonetimecodecredential.md) — A one-time passcode (OTP) credential.
