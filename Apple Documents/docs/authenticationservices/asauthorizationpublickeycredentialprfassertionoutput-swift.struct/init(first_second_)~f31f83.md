---
title: "init(first:second:)"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertionoutput-swift.struct/init(first:second:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertionoutput-swift.struct/init(first:second:)
kind: init
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# init(first:second:)

*Initializer*

Initializes an assertion output structure with one or two keys.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
init(first: SymmetricKey, second: SymmetricKey?)
```

## Parameters

- `first`: A symmetric key that’s unique to the passkey and derives from the first input.
- `second`: A second symmetric key that’s unique to the passkey, and derives from the second input, if specified.
