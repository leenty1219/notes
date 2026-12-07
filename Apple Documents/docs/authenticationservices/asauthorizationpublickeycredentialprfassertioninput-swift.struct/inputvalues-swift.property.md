---
title: "inputValues"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/inputvalues-swift.property
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/inputvalues-swift.property
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# inputValues

*Instance Property*

The input values to use when generating the PRF extension output, if specified.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
let inputValues: ASAuthorizationPublicKeyCredentialPRFAssertionInput.InputValues?
```

## Discussion

When also using [`perCredentialInputValues`](percredentialinputvalues.md), you may use the corresponding value from that dictionary instead.

## See Also

### Accessing input values

- [`inputValues(_:perCredentialInputValues:)`](inputvalues(__percredentialinputvalues_)~2ceef5.md) — The inputs for the PRF extension.
