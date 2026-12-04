---
title: "Measurement.AttributedStyle"
path: /documentation/foundation/measurement/attributedstyle
url: https://developer.apple.com/documentation/foundation/measurement/attributedstyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Measurement.AttributedStyle

*Structure*

A type that provides localized representations of measurements with an attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@dynamicMemberLookup struct AttributedStyle
```

## Overview

Use either the [`formatted()`](formatted().md) or the [`formatted(_:)`](formatted(__)~a4aaa2.md) instance method of [`Measurement`](../measurement.md) to create an attributed string representation of a measurement.

The [`formatted()`](formatted().md) method generates a string using the default measurement format style.

## Topics

### Formatting a Measurement

- [`format(_:)`](attributedstyle/format(__)~201f7f.md) — Creates a string representation of a measurement.

### Modififying a Measurement Attributed Style

- [`locale(_:)`](attributedstyle/locale(__)~845ef4.md) — Modifies the measurement format style to use the specified locale.

### Comparing Measurement Attributed Styles

- [`==(_:_:)`](==(____)~01cdb1.md) — Compare two measurements of the same `Dimension`.

### Structures

- [`Measurement.AttributedStyle.ByteCount`](attributedstyle/bytecount.md) — A format style that converts byte counts into attributed strings.

### Subscripts

- [`subscript(dynamicMember:)`](attributedstyle/subscript(dynamicmember_)-83rva~a66711.md)
- [`subscript(dynamicMember:)`](attributedstyle/subscript(dynamicmember_)-c2b1~7476ed.md)

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`FormatStyle`](../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Formatting a Measurement

- [`formatted()`](formatted().md) — Generates a locale-aware string representation of a measurement using the default measurement format style.
- [`formatted(_:)`](formatted(__)~a4aaa2.md) — Generates a locale-aware string representation of a measurement using the provided measurement format style.
- [`Measurement.FormatStyle`](formatstyle.md) — A type that provides localized representations of measurements.
