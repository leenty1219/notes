---
title: "CFNumberType"
path: /documentation/corefoundation/cfnumbertype
url: https://developer.apple.com/documentation/corefoundation/cfnumbertype
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberType

*Enumeration*

Flags used by CFNumber to indicate the data type of a value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFNumberType
```

## Overview

The type specified in the call to [`CFNumberCreate(_:_:_:)`](cfnumbercreate(______)~005584.md) is not necessarily preserved when creating a new CFNumber object. A CFNumber object uses whatever internal storage type the creation function deems appropriate. Use the [`CFNumberGetType(_:)`](cfnumbergettype(__)~48fad6.md) function to find out what type the CFNumber object used to store your value.

## Topics

### Constants

- [`CFNumberType.sInt8Type`](cfnumbertype/sint8type.md) — Eight-bit, signed integer. The `SInt8` data type is defined in `MacTypes.h`.
- [`CFNumberType.sInt16Type`](cfnumbertype/sint16type.md) — Sixteen-bit, signed integer. The `SInt16` data type is defined in `MacTypes.h`.
- [`CFNumberType.sInt32Type`](cfnumbertype/sint32type.md) — Thirty-two-bit, signed integer. The `SInt32` data type is defined in `MacTypes.h`.
- [`CFNumberType.sInt64Type`](cfnumbertype/sint64type.md) — Sixty-four-bit, signed integer. The `SInt64` data type is defined in `MacTypes.h`.
- [`CFNumberType.float32Type`](cfnumbertype/float32type.md) — Thirty-two-bit real. The `Float32` data type is defined in `MacTypes.h`.
- [`CFNumberType.float64Type`](cfnumbertype/float64type.md) — Sixty-four-bit real. The `Float64` data type is defined in `MacTypes.h` and conforms to the 64-bit IEEE 754 standard.
- [`CFNumberType.charType`](cfnumbertype/chartype.md) — Basic C `char` type.
- [`CFNumberType.shortType`](cfnumbertype/shorttype.md) — Basic C `short` type.
- [`CFNumberType.intType`](cfnumbertype/inttype.md) — Basic C `int` type.
- [`CFNumberType.longType`](cfnumbertype/longtype.md) — Basic C `long` type.
- [`CFNumberType.longLongType`](cfnumbertype/longlongtype.md) — Basic C `long long` type.
- [`CFNumberType.floatType`](cfnumbertype/floattype.md) — Basic C `float` type.
- [`CFNumberType.doubleType`](cfnumbertype/doubletype.md) — Basic C `double` type.
- [`CFNumberType.cfIndexType`](cfnumbertype/cfindextype.md) — CFIndex value.
- [`CFNumberType.nsIntegerType`](cfnumbertype/nsintegertype.md) — `NSInteger` value.
- [`CFNumberType.cgFloatType`](cfnumbertype/cgfloattype.md) — `CGFloat` value.
- [`maxType`](cfnumbertype/maxtype.md) — Same as [`CFNumberType.cgFloatType`](cfnumbertype/cgfloattype.md).

### Initializers

- [`init(rawValue:)`](cfnumbertype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Predefined Values](predefined-values.md) — CFNumber provides some predefined number values.
