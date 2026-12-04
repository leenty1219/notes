---
title: "string(from:)"
path: /documentation/foundation/bytecountformatter/string(from:)
url: https://developer.apple.com/documentation/foundation/bytecountformatter/string(from:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# string(from:)

*Instance Method*

Formats the value of the given measurement using the receiver’s `countStyle`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func string(from measurement: Measurement<UnitInformationStorage>) -> String
```

## Discussion

Converts the measurement to the units allowed by the receiver’s `allowedUnits` before formatting; depending on the value of the measurement, this may result in a string which implies an approximate value (e.g. if the measurement is too large to represent in `allowedUnits`, like `1e20 YB` expressed in `NSByteCountFormatterUseBytes`).

Throws an exception if the given measurement’s unit does not belong to the `NSUnitInformationStorage` dimension.
