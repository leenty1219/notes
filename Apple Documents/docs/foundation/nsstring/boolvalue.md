---
title: "boolValue"
path: /documentation/foundation/nsstring/boolvalue
url: https://developer.apple.com/documentation/foundation/nsstring/boolvalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# boolValue

*Instance Property*

The Boolean value of the string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var boolValue: Bool { get }
```

## Discussion

This property is [`true`](../../swift/true.md) on encountering one of “Y”, “y”, “T”, “t”, or a digit 1-9—the method ignores any trailing characters. This property is [`false`](../../swift/false.md) if the receiver doesn’t begin with a valid decimal text representation of a number.

The property assumes a decimal representation and skips whitespace at the beginning of the string. It also skips initial whitespace characters, or optional -/+ sign followed by zeroes.

## See Also

### Related Documentation

- [`scanInt32(_:)`](../scanner/scanint32(__)~19e7ea.md) — Scans for an int value from a decimal representation, returning a found value by reference. *(deprecated)*

### Getting Numeric Values

- [`doubleValue`](doublevalue.md) — The floating-point value of the string as a `double`.
- [`floatValue`](floatvalue.md) — The floating-point value of the string as a `float`.
- [`intValue`](intvalue.md) — The integer value of the string.
- [`integerValue`](integervalue.md) — The `NSInteger` value of the string.
- [`longLongValue`](longlongvalue.md) — The `long long` value of the string.
