---
title: "SizeCalculationMethod"
path: /documentation/backgroundassets/sizecalculationmethod
url: https://developer.apple.com/documentation/backgroundassets/sizecalculationmethod
kind: enum
module: Background Assets
platforms: "iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+"
---

# SizeCalculationMethod

*Enumeration*

Methods for calculating a file’s size.

**Availability:** iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+

```swift
enum SizeCalculationMethod
```

## Topics

### Enumeration Cases

- [`SizeCalculationMethod.allocated`](sizecalculationmethod/allocated.md) — A calculation method that counts the number of bytes that the file system allocated for a file.
- [`SizeCalculationMethod.logical`](sizecalculationmethod/logical.md) — A calculation method that counts the number of bytes in a file.

### Initializers

- [`init(rawValue:)`](sizecalculationmethod/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
