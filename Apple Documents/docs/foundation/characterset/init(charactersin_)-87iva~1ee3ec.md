---
title: "init(charactersIn:)"
path: /documentation/foundation/characterset/init(charactersin:)-87iva
url: https://developer.apple.com/documentation/foundation/characterset/init(charactersin:)-87iva
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(charactersIn:)

*Initializer*

Initialize with a closed range of integers.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(charactersIn range: ClosedRange<Unicode.Scalar>)
```

## Discussion

It is the caller’s responsibility to ensure that the values represent valid `Unicode.Scalar` values, if that is what is desired.
