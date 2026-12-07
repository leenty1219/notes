---
title: "prf"
path: /documentation/authenticationservices/aspasskeyregistrationcredentialextensioninput-swift.struct/prf
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredentialextensioninput-swift.struct/prf
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# prf

*Instance Property*

Input for the WebAuthn PRF extension in passkey registration requests.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var prf: ASAuthorizationPublicKeyCredentialPRFRegistrationInput? { get }
```

## See Also

### Inputs

- [`largeBlob`](largeblob.md) — Input for the WebAuthn large binary object extension in passkey registration requests.
- [`ASAuthorizationPublicKeyCredentialLargeBlobRegistrationInput`](../asauthorizationpublickeycredentiallargeblobregistrationinput-swift.struct.md) — A type that encapsulates input for large binary object extensions during registration.
- [`ASAuthorizationPublicKeyCredentialPRFRegistrationInput`](../asauthorizationpublickeycredentialprfregistrationinput-swift.struct.md) — A type that encapsulates input for PRF extensions during registration.
