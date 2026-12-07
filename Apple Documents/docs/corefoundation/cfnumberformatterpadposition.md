---
title: "CFNumberFormatterPadPosition"
path: /documentation/corefoundation/cfnumberformatterpadposition
url: https://developer.apple.com/documentation/corefoundation/cfnumberformatterpadposition
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterPadPosition

*Enumeration*

Type for constants specifying how numbers should be padded.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFNumberFormatterPadPosition
```

## Overview

For values, see [Padding Positions](padding-positions.md).

## Topics

### Enumeration Cases

- [`CFNumberFormatterPadPosition.afterPrefix`](cfnumberformatterpadposition/afterprefix.md) — Specifies the number of padding characters after the prefix.
- [`CFNumberFormatterPadPosition.afterSuffix`](cfnumberformatterpadposition/aftersuffix.md) — Specifies the number of padding characters after the suffix.
- [`CFNumberFormatterPadPosition.beforePrefix`](cfnumberformatterpadposition/beforeprefix.md) — Specifies the number of padding characters before the prefix.
- [`CFNumberFormatterPadPosition.beforeSuffix`](cfnumberformatterpadposition/beforesuffix.md) — Specifies the number of padding characters before the suffix.

### Initializers

- [`init(rawValue:)`](cfnumberformatterpadposition/init(rawvalue_)~856649.md)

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

- [`CFNumberFormatterStyle`](cfnumberformatterstyle.md) — Type for constants specifying a formatter style.
- [`CFNumberFormatterOptionFlags`](cfnumberformatteroptionflags.md) — Type for constants specifying how numbers should be parsed.
