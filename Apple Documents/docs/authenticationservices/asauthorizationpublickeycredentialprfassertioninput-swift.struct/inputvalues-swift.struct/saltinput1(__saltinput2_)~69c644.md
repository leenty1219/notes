---
title: "saltInput1(_:saltInput2:)"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/inputvalues-swift.struct/saltinput1(_:saltinput2:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertioninput-swift.struct/inputvalues-swift.struct/saltinput1(_:saltinput2:)
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# saltInput1(_:saltInput2:)

*Type Method*

The inputs for generating the PRF output secrets.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
static func saltInput1(_ saltInput1: Data, saltInput2: Data? = nil) -> ASAuthorizationPublicKeyCredentialPRFAssertionInput.InputValues
```

## Parameters

- `saltInput1`: The input the system uses when generating `first`.
- `saltInput2`: If specified, the input when generating `second`. If not specified, `second` is `nil`.

## Return Value

A configured instance of `InputValues`.
