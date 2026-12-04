---
title: "ASCredentialProviderExtensionContext"
path: /documentation/authenticationservices/ascredentialproviderextensioncontext
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderextensioncontext
kind: class
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASCredentialProviderExtensionContext

*Class*

A mechanism that credential provider extensions use to communicate with the system.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
class ASCredentialProviderExtensionContext
```

## Topics

### Configuring the extension

- [`completeExtensionConfigurationRequest()`](ascredentialproviderextensioncontext/completeextensionconfigurationrequest().md) — Completes the request to configure the extension.

### Providing credentials

- [`completeRequest(withSelectedCredential:completionHandler:)`](ascredentialproviderextensioncontext/completerequest(withselectedcredential_completionhandler_)~c2c817.md) — Provides the user-selected credential.
- [`completeAssertionRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeassertionrequest(using_completionhandler_)~149c91.md) — Complete the passkey assertion request by providing the user-selected passkey credential.
- [`completeRegistrationRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeregistrationrequest(using_completionhandler_)~bc63e9.md) — Complete the registration request by providing the newly-created passkey credential.
- [`completeOneTimeCodeRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeonetimecoderequest(using_completionhandler_)~6f92c1.md) — Provides the user-selected one-time passcode (OTP).
- [`ASPasswordCredential`](aspasswordcredential.md) — A password credential.
- [`ASPasskeyAssertionCredential`](aspasskeyassertioncredential.md) — A passkey assertion credential.
- [`ASPasskeyRegistrationCredential`](aspasskeyregistrationcredential.md) — A passkey registration credential.
- [`ASOneTimeCodeCredential`](asonetimecodecredential.md) — A one-time passcode (OTP) credential.

### Providing text to AutoFill

- [`completeRequest(withTextToInsert:completionHandler:)`](ascredentialproviderextensioncontext/completerequest(withtexttoinsert_completionhandler_)~48fce1.md) — Provides the user-selected text.

### Canceling

- [`cancelRequest(withError:)`](ascredentialproviderextensioncontext/cancelrequest(witherror_)~7a9eaf.md) — Cancels the request.

### Instance Methods

- [`completeGeneratePasswordRequest(results:completionHandler:)`](ascredentialproviderextensioncontext/completegeneratepasswordrequest(results_completionhandler_)~b1b97a.md) — Return potential passwords for the given request.
- [`completeSavePasswordRequest(completionHandler:)`](ascredentialproviderextensioncontext/completesavepasswordrequest(completionhandler_)~90eb2d.md) — Signal that a password request was successfully saved.

## Relationships

### Inherits From

- [`NSExtensionContext`](../foundation/nsextensioncontext.md) — The host app context from which an app extension is invoked.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the extension context

- [`extensionContext`](ascredentialproviderviewcontroller/extensioncontext.md) — The context your credential provider extension uses to provide information to the system.
