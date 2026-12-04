---
title: "ASPasskeyAssertionCredential"
path: /documentation/authenticationservices/aspasskeyassertioncredential
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredential
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASPasskeyAssertionCredential

*Class*

A passkey assertion credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
class ASPasskeyAssertionCredential
```

## Overview

Create a passkey assertion credential to provide a response to a passkey authentication challenge from your credential provider extension. Call [`completeAssertionRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeassertionrequest(using_completionhandler_)~149c91.md), passing your passkey assertion credential.

## Topics

### Creating a passkey assertion credential

- [`init(userHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:)`](aspasskeyassertioncredential/init(userhandle_relyingparty_signature_clientdatahash_authenticatordata_credentialid_)~2ab912.md) — Initializes a passkey assertion credential object.
- [`init(userHandle:relyingParty:signature:clientDataHash:authenticatorData:credentialID:extensionOutput:)`](aspasskeyassertioncredential/init(userhandle_relyingparty_signature_clientdatahash_authenticatordata_credentialid_extensionoutput_)~0e2095.md) — Initializes a passkey assertion credential object, optionally specifying an extension output.

### Accessing credential information

- [`authenticatorData`](aspasskeyassertioncredential/authenticatordata.md) — The authenticator data of the application that created this passkey assertion credential.
- [`clientDataHash`](aspasskeyassertioncredential/clientdatahash.md) — A hash of the client data for this credential.
- [`credentialID`](aspasskeyassertioncredential/credentialid.md) — The identifier for this credential.
- [`relyingParty`](aspasskeyassertioncredential/relyingparty.md) — The relying party associated with this passkey.
- [`signature`](aspasskeyassertioncredential/signature.md) — The cryptographic signature of this credential.
- [`userHandle`](aspasskeyassertioncredential/userhandle.md) — The user handle of this passkey.

### Accessing extension output

- [`extensionOutput`](aspasskeyassertioncredential/extensionoutput-7t6rn.md) — An output from WebAuthn extensions.
- [`ASPasskeyAssertionCredentialExtensionOutput`](aspasskeyassertioncredentialextensionoutput-swift.struct.md) — A type that encapsulates output for various WebAuthn extensions during passkey assertion.

### Initializers

- [`init(coder:)`](aspasskeyassertioncredential/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Providing credentials

- [`completeRequest(withSelectedCredential:completionHandler:)`](ascredentialproviderextensioncontext/completerequest(withselectedcredential_completionhandler_)~c2c817.md) — Provides the user-selected credential.
- [`completeAssertionRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeassertionrequest(using_completionhandler_)~149c91.md) — Complete the passkey assertion request by providing the user-selected passkey credential.
- [`completeRegistrationRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeregistrationrequest(using_completionhandler_)~bc63e9.md) — Complete the registration request by providing the newly-created passkey credential.
- [`completeOneTimeCodeRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeonetimecoderequest(using_completionhandler_)~6f92c1.md) — Provides the user-selected one-time passcode (OTP).
- [`ASPasswordCredential`](aspasswordcredential.md) — A password credential.
- [`ASPasskeyRegistrationCredential`](aspasskeyregistrationcredential.md) — A passkey registration credential.
- [`ASOneTimeCodeCredential`](asonetimecodecredential.md) — A one-time passcode (OTP) credential.
