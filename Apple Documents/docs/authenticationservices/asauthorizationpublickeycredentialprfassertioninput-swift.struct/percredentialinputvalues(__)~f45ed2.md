---
title: "perCredentialInputValues(_:)"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/percredentialinputvalues(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/percredentialinputvalues(_:)
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# perCredentialInputValues(_:)

*Type Method*

The inputs for the PRF extension, when not specifying general input values.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
static func perCredentialInputValues(_ perCredentialInputValues: [Data : ASAuthorizationPublicKeyCredentialPRFAssertionInput.InputValues]) -> ASAuthorizationPublicKeyCredentialPRFAssertionInput
```

## Parameters

- `perCredentialInputValues`: This dictionary maps `credentialID` values to input values. If the user selects a passkey with a `credentialID` that matches one of these keys, the extension uses the corresponding input values. If the selected passkey doesn’t match, it doesn’t return a PRF result. When using this option, the dictionary needs to be nonempty and the request needs to use `allowedCredentials`.

## Return Value

A configured instance of `ASAuthorizationPublicKeyCredentialPRFAssertionInput`.

## See Also

### Accessing per-credential input values

- [`perCredentialInputValues`](percredentialinputvalues.md) — A map of credential identifiers to input values for the PRF extension.
