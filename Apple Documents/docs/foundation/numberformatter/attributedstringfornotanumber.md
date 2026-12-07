---
title: "attributedStringForNotANumber"
path: /documentation/foundation/numberformatter/attributedstringfornotanumber
url: https://developer.apple.com/documentation/foundation/numberformatter/attributedstringfornotanumber
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# attributedStringForNotANumber

*Instance Property*

The attributed string the receiver uses to display “not a number” values.

**Availability:** macOS 10.0+

```swift
@NSCopying var attributedStringForNotANumber: NSAttributedString { get set }
```

## Discussion

By default “not a number” values are displayed as the string “NaN”.

### Special Considerations

This method is for use with formatters using `NSNumberFormatterBehavior10_0` behavior.

## See Also

### Configuring the Display of Numeric Values

- [`textAttributesForNegativeValues`](textattributesfornegativevalues.md) — The text attributes to be used in displaying negative values.
- [`textAttributesForPositiveValues`](textattributesforpositivevalues.md) — The text attributes to be used in displaying positive values.
- [`attributedStringForZero`](attributedstringforzero.md) — The attributed string that the receiver uses to display zero values.
- [`textAttributesForZero`](textattributesforzero.md) — The text attributes used to display a zero value.
- [`attributedStringForNil`](attributedstringfornil.md) — The attributed string the receiver uses to display `nil` values.
- [`textAttributesForNil`](textattributesfornil.md) — The text attributes used to display the `nil` symbol.
- [`textAttributesForNotANumber`](textattributesfornotanumber.md) — The text attributes used to display the NaN (“not a number”) string.
- [`textAttributesForPositiveInfinity`](textattributesforpositiveinfinity.md) — The text attributes used to display the positive infinity symbol.
- [`textAttributesForNegativeInfinity`](textattributesfornegativeinfinity.md) — The text attributes used to display the negative infinity symbol.
