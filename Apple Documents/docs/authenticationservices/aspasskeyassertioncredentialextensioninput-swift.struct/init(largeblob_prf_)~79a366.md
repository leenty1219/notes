---
title: "init(largeBlob:prf:)"
path: /documentation/authenticationservices/aspasskeyassertioncredentialextensioninput-swift.struct/init(largeblob:prf:)
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredentialextensioninput-swift.struct/init(largeblob:prf:)
kind: init
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# init(largeBlob:prf:)

*Initializer*

Creates a passkey assertion input.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
init(largeBlob: ASAuthorizationPublicKeyCredentialLargeBlobAssertionInput? = nil, prf: ASAuthorizationPublicKeyCredentialPRFAssertionInput? = nil)
```

## Parameters

- `largeBlob`: Input for the WebAuthn `largeBlob` extension.
- `prf`: Input for the WebAuthn PRF extension.

## See Also

### Creating an assertion input

- [`ASAuthorizationPublicKeyCredentialLargeBlobAssertionInput`](../asauthorizationpublickeycredentiallargeblobassertioninput-swift.struct.md) — A type that represents input for the binary large object extension in passkey assertion requests.
- [`ASAuthorizationPublicKeyCredentialPRFAssertionInput`](../asauthorizationpublickeycredentialprfassertioninput-swift.struct.md) — A type that represents input for the web authentication PRF extension in passkey assertion requests.
