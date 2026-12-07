---
title: "ASPasskeyRegistrationCredential"
path: /documentation/authenticationservices/aspasskeyregistrationcredential
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredential
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASPasskeyRegistrationCredential

*Class*

A passkey registration credential.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
class ASPasskeyRegistrationCredential
```

## Overview

Create a passkey registration credential to provide a response to a passkey registration request from your credential provider extension. Call [`completeRegistrationRequest(using:completionHandler:)`](ascredentialproviderextensioncontext/completeregistrationrequest(using_completionhandler_)~bc63e9.md), passing your passkey registration credential.

## Topics

### Creating a passkey registration credential

- [`init(relyingParty:clientDataHash:credentialID:attestationObject:)`](aspasskeyregistrationcredential/init(relyingparty_clientdatahash_credentialid_attestationobject_)~4870db.md) — Initializes a passkey registration credential object.
- [`init(relyingParty:clientDataHash:credentialID:attestationObject:extensionOutput:)`](aspasskeyregistrationcredential/init(relyingparty_clientdatahash_credentialid_attestationobject_extensionoutput_)~fe3183.md) — Initializes a passkey registration credential object.

### Accessing credential information

- [`attestationObject`](aspasskeyregistrationcredential/attestationobject.md) — The attestation object for this passkey.
- [`clientDataHash`](aspasskeyregistrationcredential/clientdatahash.md) — A hash of the client data for this credential.
- [`credentialID`](aspasskeyregistrationcredential/credentialid.md) — The identifier for this credential.
- [`relyingParty`](aspasskeyregistrationcredential/relyingparty.md) — The relying party associated with this passkey.

### Accessing extension output

- [`extensionOutput`](aspasskeyregistrationcredential/extensionoutput-2lf9m.md) — An output from WebAuthn extensions.
- [`ASPasskeyRegistrationCredentialExtensionOutput`](aspasskeyregistrationcredentialextensionoutput-swift.struct.md) — A type that encapsulates output for various WebAuthn extensions during passkey assertion.

### Initializers

- [`init(coder:)`](aspasskeyregistrationcredential/init(coder_)~4dd5ba.md)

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
- [`ASPasskeyAssertionCredential`](aspasskeyassertioncredential.md) — A passkey assertion credential.
- [`ASOneTimeCodeCredential`](asonetimecodecredential.md) — A one-time passcode (OTP) credential.
