---
title: "NSDecimalIsNotANumber(_:)"
path: /documentation/foundation/nsdecimalisnotanumber(_:)
url: https://developer.apple.com/documentation/foundation/nsdecimalisnotanumber(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalIsNotANumber(_:)

*Function*

Returns a Boolean that indicates whether a given decimal contains a valid number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSDecimalIsNotANumber(_ dcm: UnsafePointer<Decimal>) -> Bool
```

## Return Value

[`false`](../swift/false.md) if the value in `dcm` represents a valid number, otherwise [`true`](../swift/true.md).

## Discussion

For more information, see [Number and Value Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NumbersandValues/NumbersandValues.html#//apple_ref/doc/uid/10000038i).
