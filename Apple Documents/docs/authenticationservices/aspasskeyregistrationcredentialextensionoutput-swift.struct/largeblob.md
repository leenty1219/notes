---
title: "largeBlob"
path: /documentation/authenticationservices/aspasskeyregistrationcredentialextensionoutput-swift.struct/largeblob
url: https://developer.apple.com/documentation/authenticationservices/aspasskeyregistrationcredentialextensionoutput-swift.struct/largeblob
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# largeBlob

*Instance Property*

The output for a large binary object operation during passkey registration.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var largeBlob: ASAuthorizationPublicKeyCredentialLargeBlobRegistrationOutput? { get }
```

## See Also

### Inspecting properties

- [`ASAuthorizationPublicKeyCredentialLargeBlobRegistrationOutput`](../asauthorizationpublickeycredentiallargeblobregistrationoutput-swift.struct.md) — The result of the large binary object support check, resulting from a passkey registration response.
- [`prf`](prf.md) — The outputs of the WebAuthn PRF extension in passkey registration requests.
- [`ASAuthorizationPublicKeyCredentialPRFRegistrationOutput`](../asauthorizationpublickeycredentialprfregistrationoutput-swift.struct.md) — A type to represent outputs of the web authentication PRF extension, when requesting them during a registration.
