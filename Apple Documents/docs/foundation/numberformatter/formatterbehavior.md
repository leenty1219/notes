---
title: "formatterBehavior"
path: /documentation/foundation/numberformatter/formatterbehavior
url: https://developer.apple.com/documentation/foundation/numberformatter/formatterbehavior
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# formatterBehavior

*Instance Property*

The formatter behavior of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var formatterBehavior: NumberFormatter.Behavior { get set }
```

## See Also

### Related Documentation

- [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)

### Configuring Formatter Behavior and Style

- [`setDefaultFormatterBehavior(_:)`](setdefaultformatterbehavior(__)~0b97fe.md) — Sets the default formatter behavior for new instances of `NSNumberFormatter` .
- [`defaultFormatterBehavior()`](defaultformatterbehavior().md) — Returns an `NSNumberFormatterBehavior` constant that indicates default formatter behavior for new instances of `NSNumberFormatter`.
- [`numberStyle`](numberstyle.md) — The number style used by the receiver.
- [`generatesDecimalNumbers`](generatesdecimalnumbers.md) — Determines whether the receiver creates instances of [`NSDecimalNumber`](../nsdecimalnumber.md) when it converts strings to number objects.
