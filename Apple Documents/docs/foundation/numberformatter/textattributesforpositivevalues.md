---
title: "textAttributesForPositiveValues"
path: /documentation/foundation/numberformatter/textattributesforpositivevalues
url: https://developer.apple.com/documentation/foundation/numberformatter/textattributesforpositivevalues
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# textAttributesForPositiveValues

*Instance Property*

The text attributes to be used in displaying positive values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var textAttributesForPositiveValues: [String : Any]? { get set }
```

## Discussion

This property is a dictionary that contains the attributes used to display positive values.

## See Also

### Configuring the Display of Numeric Values

- [`textAttributesForNegativeValues`](textattributesfornegativevalues.md) — The text attributes to be used in displaying negative values.
- [`attributedStringForZero`](attributedstringforzero.md) — The attributed string that the receiver uses to display zero values.
- [`textAttributesForZero`](textattributesforzero.md) — The text attributes used to display a zero value.
- [`attributedStringForNil`](attributedstringfornil.md) — The attributed string the receiver uses to display `nil` values.
- [`textAttributesForNil`](textattributesfornil.md) — The text attributes used to display the `nil` symbol.
- [`attributedStringForNotANumber`](attributedstringfornotanumber.md) — The attributed string the receiver uses to display “not a number” values.
- [`textAttributesForNotANumber`](textattributesfornotanumber.md) — The text attributes used to display the NaN (“not a number”) string.
- [`textAttributesForPositiveInfinity`](textattributesforpositiveinfinity.md) — The text attributes used to display the positive infinity symbol.
- [`textAttributesForNegativeInfinity`](textattributesfornegativeinfinity.md) — The text attributes used to display the negative infinity symbol.
