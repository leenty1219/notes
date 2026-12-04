---
title: "includesUnit"
path: /documentation/foundation/bytecountformatter/includesunit
url: https://developer.apple.com/documentation/foundation/bytecountformatter/includesunit
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# includesUnit

*Instance Property*

Determines whether to include the units in the resulting formatted string.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var includesUnit: Bool { get set }
```

## Discussion

If set to [`true`](../../swift/true.md) and [`includesCount`](includescount.md) is set to [`false`](../../swift/false.md), no count is displayed. For example, a value of 723 KB is formatted as `KB`.

You can get the set this property to [`true`](../../swift/true.md) and the [`includesCount`](includescount.md) to [`true`](../../swift/true.md) individually to get both parts, separately. Note that putting them together yourself via string concatenation may be incorrect for some locales.

The default value is [`true`](../../swift/true.md).

> **Note**
>
>  Setting this value to [`false`](../../swift/false.md) and [`includesCount`](includescount.md) to [`false`](../../swift/false.md) results in an empty string.

## See Also

### Setting Formatting Styles

- [`formattingContext`](formattingcontext.md) — Specify the formatting context for the formatted string.
- [`countStyle`](countstyle-swift.property.md) — Specify the number of bytes to be used for kilobytes.
- [`allowsNonnumericFormatting`](allowsnonnumericformatting.md) — Determines whether to allow more natural display of some values.
- [`includesActualByteCount`](includesactualbytecount.md) — Determines whether to include the number of bytes after the formatted string.
- [`isAdaptive`](isadaptive.md) — Determines the display style of the size representation.
- [`allowedUnits`](allowedunits.md) — Specify the units that can be used in the output.
- [`includesCount`](includescount.md) — Determines whether to include the count in the resulting formatted string.
- [`zeroPadsFractionDigits`](zeropadsfractiondigits.md) — Determines whether to zero pad fraction digits so a consistent number of characters is displayed in a representation.
