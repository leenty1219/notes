---
title: "addressComponents"
path: /documentation/foundation/nstextcheckingresult/addresscomponents
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/addresscomponents
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addressComponents

*Instance Property*

The address dictionary of a type checking result.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var addressComponents: [NSTextCheckingKey : String]? { get }
```

## Discussion

The dictionary keys are described in [Keys for Address Components](../keys-for-address-components.md).

## See Also

### Text Checking Results for Addresses

- [`addressCheckingResult(range:components:)`](addresscheckingresult(range_components_)~819ec9.md) — Creates and returns a text checking result with the specified address components.
