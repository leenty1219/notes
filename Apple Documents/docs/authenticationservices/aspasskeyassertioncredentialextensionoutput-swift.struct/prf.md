---
title: "prf"
path: /documentation/authenticationservices/aspasskeyassertioncredentialextensionoutput-swift.struct/prf
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyassertioncredentialextensionoutput-swift.struct/prf
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# prf

*Instance Property*

The outputs of the WebAuthn PRF extension in passkey assertion requests.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var prf: ASAuthorizationPublicKeyCredentialPRFAssertionOutput? { get }
```

## See Also

### Inspecting properties

- [`largeBlob`](largeblob.md) — The output for a large binary object operation during passkey assertion.
- [`ASAuthorizationPublicKeyCredentialLargeBlobAssertionOutput`](../asauthorizationpublickeycredentiallargeblobassertionoutput-swift.struct.md) — A type to represent the output of the requested large binary object operation, which returns in a passkey sign-in response.
- [`ASAuthorizationPublicKeyCredentialPRFAssertionOutput`](../asauthorizationpublickeycredentialprfassertionoutput-swift.struct.md) — A type to represent outputs of the web authentication PRF extension, when requesting them during an assertion.
