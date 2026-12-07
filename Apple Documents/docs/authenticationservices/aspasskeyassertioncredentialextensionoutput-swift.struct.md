---
title: "ASPasskeyAssertionCredentialExtensionOutput"
path: /documentation/authenticationservices/aspasskeyassertioncredentialextensionoutput-swift.struct
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredentialextensionoutput-swift.struct
kind: struct
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# ASPasskeyAssertionCredentialExtensionOutput

*Structure*

A type that encapsulates output for various WebAuthn extensions during passkey assertion.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
struct ASPasskeyAssertionCredentialExtensionOutput
```

## Topics

### Creating an extension output instance

- [`init(largeBlob:prf:)`](aspasskeyassertioncredentialextensionoutput-swift.struct/init(largeblob_prf_)~79a366.md) — Creates an extension output instance.

### Inspecting properties

- [`largeBlob`](aspasskeyassertioncredentialextensionoutput-swift.struct/largeblob.md) — The output for a large binary object operation during passkey assertion.
- [`ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput`](asauthorizationpublickeycredentiallargeblobassertionoutput-swift.struct.md) — A type to represent the output of the requested large binary object operation, which returns in a passkey sign-in response.
- [`prf`](aspasskeyassertioncredentialextensionoutput-swift.struct/prf.md) — The outputs of the WebAuthn PRF extension in passkey assertion requests.
- [`ASAuthorizationPublicKeyCredentialPRFAssertionOutput`](asauthorizationpublickeycredentialprfassertionoutput-swift.struct.md) — A type to represent outputs of the web authentication PRF extension, when requesting them during an assertion.

## See Also

### Accessing extension output

- [`extensionOutput`](aspasskeyassertioncredential/extensionoutput-7t6rn.md) — An output from WebAuthn extensions.
