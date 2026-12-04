---
title: "formattingContext"
path: /documentation/foundation/numberformatter/formattingcontext
url: https://developer.apple.com/documentation/foundation/numberformatter/formattingcontext
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# formattingContext

*Instance Property*

The capitalization formatting context used when formatting a number.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var formattingContext: Formatter.Context { get set }
```

## Discussion

Defaults to NSFormattingContextUnknown.

## See Also

### Configuring Numeric Formats

- [`format`](format.md) — The receiver’s format.
- [`formatWidth`](formatwidth.md) — The format width used by the receiver.
- [`negativeFormat`](negativeformat.md) — The format the receiver uses to display negative values.
- [`positiveFormat`](positiveformat.md) — The format the receiver uses to display positive values.
- [`multiplier`](multiplier.md) — The multiplier of the receiver.
