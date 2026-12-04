---
title: "defaultFormatterBehavior()"
path: /documentation/foundation/numberformatter/defaultformatterbehavior()
url: https://developer.apple.com/documentation/foundation/numberformatter/defaultformatterbehavior()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# defaultFormatterBehavior()

*Type Method*

Returns an `NSNumberFormatterBehavior` constant that indicates default formatter behavior for new instances of `NSNumberFormatter`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func defaultFormatterBehavior() -> NumberFormatter.Behavior
```

## Return Value

An `NSNumberFormatterBehavior` constant that indicates default formatter behavior for new instances of `NSNumberFormatter`.

## See Also

### Configuring Formatter Behavior and Style

- [`formatterBehavior`](formatterbehavior.md) — The formatter behavior of the receiver.
- [`setDefaultFormatterBehavior(_:)`](setdefaultformatterbehavior(__)~0b97fe.md) — Sets the default formatter behavior for new instances of `NSNumberFormatter` .
- [`numberStyle`](numberstyle.md) — The number style used by the receiver.
- [`generatesDecimalNumbers`](generatesdecimalnumbers.md) — Determines whether the receiver creates instances of [`NSDecimalNumber`](../nsdecimalnumber.md) when it converts strings to number objects.
