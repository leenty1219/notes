---
title: "multiplier"
path: /documentation/foundation/numberformatter/multiplier
url: https://developer.apple.com/documentation/foundation/numberformatter/multiplier
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# multiplier

*Instance Property*

The multiplier of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var multiplier: NSNumber? { get set }
```

## Discussion

A multiplier is a factor used in conversions between numbers and strings (that is, numbers as stored and numbers as displayed). When the input value is a string, the multiplier is used to divide, and when the input value is a number, the multiplier is used to multiply. These operations allow the formatted values to be different from the values that a program manipulates internally.

## See Also

### Configuring Numeric Formats

- [`format`](format.md) — The receiver’s format.
- [`formattingContext`](formattingcontext.md) — The capitalization formatting context used when formatting a number.
- [`formatWidth`](formatwidth.md) — The format width used by the receiver.
- [`negativeFormat`](negativeformat.md) — The format the receiver uses to display negative values.
- [`positiveFormat`](positiveformat.md) — The format the receiver uses to display positive values.
