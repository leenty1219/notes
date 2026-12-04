---
title: "inputValues"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationinput-swift.struct/inputvalues-swift.property
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationinput-swift.struct/inputvalues-swift.property
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# inputValues

*Instance Property*

The input values to use when generating the PRF extension, if specified.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
let inputValues: ASAuthorizationPublicKeyCredentialPRFRegistrationInput.InputValues?
```

## Discussion

If this property isn’t specified, the output only indicates whether there’s support for the extension.

## See Also

### Working with PRF inputs

- [`ASAuthorizationPublicKeyCredentialPRFRegistrationInput.InputValues`](inputvalues-swift.typealias.md) — The type of the registration input values property.
- [`inputValues(_:)`](inputvalues(__)~032d12.md) — The inputs for the PRF extension to evaluate if the new passkey supports the extension.
