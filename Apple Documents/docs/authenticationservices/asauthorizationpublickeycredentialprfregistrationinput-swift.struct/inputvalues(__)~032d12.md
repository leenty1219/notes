---
title: "inputValues(_:)"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationinput-swift.struct/inputvalues(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationinput-swift.struct/inputvalues(_:)
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# inputValues(_:)

*Type Method*

The inputs for the PRF extension to evaluate if the new passkey supports the extension.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
static func inputValues(_ inputValues: ASAuthorizationPublicKeyCredentialPRFRegistrationInput.InputValues) -> ASAuthorizationPublicKeyCredentialPRFRegistrationInput
```

## Parameters

- `inputValues`: The inputs to use for generating the PRF.

## Return Value

A configured instance of `ASAuthorizationPublicKeyCredentialPRFRegistrationInput`.

## See Also

### Working with PRF inputs

- [`inputValues`](inputvalues-swift.property.md) — The input values to use when generating the PRF extension, if specified.
- [`ASAuthorizationPublicKeyCredentialPRFRegistrationInput.InputValues`](inputvalues-swift.typealias.md) — The type of the registration input values property.
