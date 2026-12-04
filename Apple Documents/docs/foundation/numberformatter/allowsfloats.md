---
title: "allowsFloats"
path: /documentation/foundation/numberformatter/allowsfloats
url: https://developer.apple.com/documentation/foundation/numberformatter/allowsfloats
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowsFloats

*Instance Property*

Determines whether the receiver allows as input floating-point values (that is, values that include the period character [`.`]).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allowsFloats: Bool { get set }
```

## Discussion

By default, floating point values are allowed.

## See Also

### Managing Input and Output Attributes

- [`minimum`](minimum.md) — The lowest number allowed as input by the receiver.
- [`maximum`](maximum.md) — The highest number allowed as input by the receiver.
