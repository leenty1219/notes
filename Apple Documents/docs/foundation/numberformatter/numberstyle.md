---
title: "numberStyle"
path: /documentation/foundation/numberformatter/numberstyle
url: https://developer.apple.com/documentation/foundation/numberformatter/numberstyle
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# numberStyle

*Instance Property*

The number style used by the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var numberStyle: NumberFormatter.Style { get set }
```

## Discussion

Styles are essentially predetermined sets of values for certain properties. Examples of number-formatter styles are those used for decimal values, percentage values, and currency.

## See Also

### Configuring Formatter Behavior and Style

- [`formatterBehavior`](formatterbehavior.md) — The formatter behavior of the receiver.
- [`setDefaultFormatterBehavior(_:)`](setdefaultformatterbehavior(__)~0b97fe.md) — Sets the default formatter behavior for new instances of `NSNumberFormatter` .
- [`defaultFormatterBehavior()`](defaultformatterbehavior().md) — Returns an `NSNumberFormatterBehavior` constant that indicates default formatter behavior for new instances of `NSNumberFormatter`.
- [`generatesDecimalNumbers`](generatesdecimalnumbers.md) — Determines whether the receiver creates instances of [`NSDecimalNumber`](../nsdecimalnumber.md) when it converts strings to number objects.
