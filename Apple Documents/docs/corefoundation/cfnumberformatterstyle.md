---
title: "CFNumberFormatterStyle"
path: /documentation/corefoundation/cfnumberformatterstyle
url: https://developer.apple.com/documentation/corefoundation/cfnumberformatterstyle
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterStyle

*Enumeration*

Type for constants specifying a formatter style.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFNumberFormatterStyle
```

## Overview

For values, see [Number Formatter Styles](number-formatter-styles.md).

## Topics

### Enumeration Cases

- [`CFNumberFormatterStyle.currencyAccountingStyle`](cfnumberformatterstyle/currencyaccountingstyle.md)
- [`CFNumberFormatterStyle.currencyISOCodeStyle`](cfnumberformatterstyle/currencyisocodestyle.md)
- [`CFNumberFormatterStyle.currencyPluralStyle`](cfnumberformatterstyle/currencypluralstyle.md)
- [`CFNumberFormatterStyle.currencyStyle`](cfnumberformatterstyle/currencystyle.md) — Specifies a currency style format.
- [`CFNumberFormatterStyle.decimalStyle`](cfnumberformatterstyle/decimalstyle.md) — Specifies a decimal style format.
- [`CFNumberFormatterStyle.noStyle`](cfnumberformatterstyle/nostyle.md) — Specifies no style.
- [`CFNumberFormatterStyle.ordinalStyle`](cfnumberformatterstyle/ordinalstyle.md)
- [`CFNumberFormatterStyle.percentStyle`](cfnumberformatterstyle/percentstyle.md) — Specifies a percent style format.
- [`CFNumberFormatterStyle.scientificStyle`](cfnumberformatterstyle/scientificstyle.md) — Specifies a scientific style format.
- [`CFNumberFormatterStyle.spellOutStyle`](cfnumberformatterstyle/spelloutstyle.md) — Specifies a spelled out format.

### Initializers

- [`init(rawValue:)`](cfnumberformatterstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CFNumberFormatterOptionFlags`](cfnumberformatteroptionflags.md) — Type for constants specifying how numbers should be parsed.
- [`CFNumberFormatterPadPosition`](cfnumberformatterpadposition.md) — Type for constants specifying how numbers should be padded.
