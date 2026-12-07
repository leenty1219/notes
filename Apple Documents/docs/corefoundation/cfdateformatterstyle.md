---
title: "CFDateFormatterStyle"
path: /documentation/corefoundation/cfdateformatterstyle
url: https://developer.apple.com/documentation/corefoundation/cfdateformatterstyle
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterStyle

*Enumeration*

Data type for predefined date and time format styles.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFDateFormatterStyle
```

## Overview

For possible values, see [Date Formatter Styles](date_formatter_styles.md)

## Topics

### Enumeration Cases

- [`CFDateFormatterStyle.fullStyle`](cfdateformatterstyle/fullstyle.md) — Specifies a full style with complete details, such as “Tuesday, April 12, 1952 AD” or “3:30:42pm PST”.
- [`CFDateFormatterStyle.longStyle`](cfdateformatterstyle/longstyle.md) — Specifies a long style, typically with full text, such as “November 23, 1937” or “3:30:32pm”.
- [`CFDateFormatterStyle.mediumStyle`](cfdateformatterstyle/mediumstyle.md) — Specifies a medium style, typically with abbreviated text, such as “Nov 23, 1937”.
- [`CFDateFormatterStyle.noStyle`](cfdateformatterstyle/nostyle.md) — Specifies no output.
- [`CFDateFormatterStyle.shortStyle`](cfdateformatterstyle/shortstyle.md) — Specifies a short style, typically numeric only, such as “11/23/37” or “3:30pm”.

### Initializers

- [`init(rawValue:)`](cfdateformatterstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
