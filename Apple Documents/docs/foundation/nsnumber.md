---
title: "NSNumber"
path: /documentation/foundation/nsnumber
url: https://developer.apple.com/documentation/foundation/nsnumber
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSNumber

*Class*

An object wrapper for primitive scalar numeric values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSNumber
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

`NSNumber` is a subclass of `NSValue` that offers a value as any C scalar (numeric) type. It defines a set of methods specifically for setting and accessing the value as a signed or unsigned `char`, `short int`, `int`, `long int`, `long long int`, `float`, or `double` or as a `BOOL`. (Note that number objects do not necessarily preserve the type they are created with.) It also defines a [`compare(_:)`](nsnumber/compare(__)~fdc881.md) method to determine the ordering of two `NSNumber` objects.

`NSNumber` is “toll-free bridged” with its Core Foundation counterparts: [`CFNumber`](../corefoundation/cfnumber.md) for integer and floating point values, and [`CFBoolean`](../corefoundation/cfboolean.md) for Boolean values. See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

### Value Conversions

`NSNumber` provides readonly properties that return the object’s stored value converted to a particular Boolean, integer, unsigned integer, or floating point C scalar type. Because numeric types have different storage capabilities, attempting to initialize with a value of one type and access the value of another type may produce an erroneous result—for example, initializing with a `double` value exceeding `FLT_MAX` and accessing its [`floatValue`](nsnumber/floatvalue.md), or initializing with an negative integer value and accessing its [`uintValue`](nsnumber/uintvalue.md). In some cases, attempting to initialize with a value of a type and access the value of another type may result in loss of precision—for example, initializing with a `double` value with many significant digits and accessing its [`floatValue`](nsnumber/floatvalue.md), or initializing with a large integer value and accessing its [`int8Value`](nsnumber/int8value.md).

An `NSNumber` object initialized with a value of a particular type accessing the converted value of a different *kind* of type, such as `unsigned int` and `float`, will convert its stored value to that converted type in the following ways:

| `Value` | [`boolValue`](nsnumber/boolvalue.md) | [`intValue`](nsnumber/intvalue-95zzp.md) | [`uintValue`](nsnumber/uintvalue.md) | [`floatValue`](nsnumber/floatvalue.md) |
|---|---|---|---|---|
| [`false`](../swift/false.md) | [`false`](../swift/false.md) | `0` | `0` | `0.0` |
| [`true`](../swift/true.md) | [`true`](../swift/true.md) | `1` | `1` | `1.0` |

| `Value` | [`boolValue`](nsnumber/boolvalue.md) | [`intValue`](nsnumber/intvalue-95zzp.md) | [`uintValue`](nsnumber/uintvalue.md) | [`floatValue`](nsnumber/floatvalue.md) |
|---|---|---|---|---|
| `0` | [`false`](../swift/false.md) | `0` | `0` | `0.0` |
| `1` | [`true`](../swift/true.md) | `1` | `1` | `1.0` |
| `-1` | [`true`](../swift/true.md) | `-1` | *invalid, erroneous result* | `-1.0` |

| `Value` | [`boolValue`](nsnumber/boolvalue.md) | [`intValue`](nsnumber/intvalue-95zzp.md) | [`uintValue`](nsnumber/uintvalue.md) | [`floatValue`](nsnumber/floatvalue.md) |
|---|---|---|---|---|
| `0` | [`false`](../swift/false.md) | `0` | `0` | `0.0` |
| `1` | [`true`](../swift/true.md) | `1` | `1` | `1.0` |

| `Value` | [`boolValue`](nsnumber/boolvalue.md) | [`intValue`](nsnumber/intvalue-95zzp.md) | [`uintValue`](nsnumber/uintvalue.md) | [`floatValue`](nsnumber/floatvalue.md) |
|---|---|---|---|---|
| `0.0` | [`false`](../swift/false.md) | `0` | `0` | `0.0` |
| `1.0` | [`true`](../swift/true.md) | `1` | `1` | `1.0` |
| `-1.0` | [`true`](../swift/true.md) | `-1` | *invalid, erroneous result* | `-1.0` |

### Subclassing Notes

As with any class cluster, subclasses of `NSNumber` must override the primitive methods of its superclass, `NSValue`. In addition, there are two requirements around the data type your subclass represents:

1. Your implementation of [`objCType`](nsvalue/objctype.md) must return one of “`c`”, “`C`”, “`s`”, “`S`”, “`i`”, “`I`”, “`l`”, “`L`”, “`q`”, “`Q`”, “`f`”, and “`d`”. This is required for the other methods of [`NSNumber`](nsnumber.md) to behave correctly.
2. Your subclass must override the accessor method that corresponds to the declared type—for example, if your implementation of [`objCType`](nsvalue/objctype.md) returns  “`i`”, you must override [`int32Value`](nsnumber/int32value.md).

## Topics

### Initializing an NSNumber Object

- [`init(value:)`](nsnumber/init(value_)-1ojz2~afba2d.md) — Returns an `NSNumber` object initialized to contain a given value, treated as a `BOOL`.
- [`init(value:)`](nsnumber/init(value_)-8krjs~8c8e25.md) — Returns an `NSNumber` object initialized to contain a given value, treated as a signed `char`.
- [`init(value:)`](nsnumber/init(value_)-15chk~aee8d8.md) — Returns an `NSNumber` object initialized to contain `value`, treated as a `double`.
- [`init(value:)`](nsnumber/init(value_)-2vlwk~b8e98c.md) — Returns an `NSNumber` object initialized to contain a given value, treated as a `float`.
- [`init(value:)`](nsnumber/init(value_)-7jvmg~a2f901.md) — Returns an `NSNumber` object initialized to contain a given value, treated as a signed `int`.
- [`init(value:)`](nsnumber/init(value_)-5jcjl~e17bc9.md) — Returns an `NSNumber` object initialized to contain a given value, treated as an `NSInteger`.
- [`init(value:)`](nsnumber/init(value_)-40ad0~cafc39.md) — Returns an `NSNumber` object initialized to contain `value`, treated as a signed `long long`.
- [`init(value:)`](nsnumber/init(value_)-16drx~1d820d.md) — Returns an `NSNumber` object initialized to contain a given value, treated as a signed `short`.
- [`init(value:)`](nsnumber/init(value_)-8se67~216698.md) — Returns an `NSNumber` object initialized to contain a given value, treated as an `unsigned char`.
- [`init(value:)`](nsnumber/init(value_)-47coa~f0ff59.md) — Returns an `NSNumber` object initialized to contain a given value, treated as an `unsigned int`.
- [`init(value:)`](nsnumber/init(value_)-3l4ek~0611be.md) — Returns an `NSNumber` object initialized to contain a given value, treated as an `NSUInteger`.
- [`init(value:)`](nsnumber/init(value_)-43lc7~e07c4a.md) — Returns an `NSNumber` object initialized to contain a given value, treated as an `unsigned long long`.
- [`init(value:)`](nsnumber/init(value_)-87y9m~ef9435.md) — Returns an `NSNumber` object initialized to contain a given value, treated as an `unsigned short`.

### Accessing Numeric Values

- [`boolValue`](nsnumber/boolvalue.md) — The number object’s value expressed as a Boolean value.
- [`int8Value`](nsnumber/int8value.md) — The number object’s value expressed as a `char`.
- [`decimalValue`](nsnumber/decimalvalue.md) — The number object’s value expressed as an [`Decimal`](decimal.md) structure.
- [`doubleValue`](nsnumber/doublevalue.md) — The number object’s value expressed as a `double`, converted as necessary.
- [`floatValue`](nsnumber/floatvalue.md) — The number object’s value expressed as a `float`, converted as necessary.
- [`int32Value`](nsnumber/int32value.md) — The number object’s value expressed as an `int`, converted as necessary.
- [`intValue`](nsnumber/intvalue-95zzp.md) — The number object’s value expressed as an `NSInteger` object, converted as necessary.
- [`int64Value`](nsnumber/int64value.md) — The number object’s value expressed as a `long long`, converted as necessary.
- [`int16Value`](nsnumber/int16value.md) — The number object’s value expressed as a `short`, converted as necessary.
- [`uint8Value`](nsnumber/uint8value.md) — The number object’s value expressed as an unsigned `char`, converted as necessary.
- [`uintValue`](nsnumber/uintvalue.md) — The number object’s value expressed as an `NSUInteger` object, converted as necessary.
- [`uint32Value`](nsnumber/uint32value.md) — The number object’s value expressed as an unsigned `int`, converted as necessary.
- [`uint64Value`](nsnumber/uint64value.md) — The number object’s value expressed as an unsigned `long long`, converted as necessary.
- [`uint16Value`](nsnumber/uint16value.md) — The number object’s value expressed as an unsigned `short`, converted as necessary.

### Retrieving String Representations

- [`description(withLocale:)`](nsnumber/description(withlocale_)~61f96a.md) — Returns a string that represents the contents of the number object for a given locale.
- [`stringValue`](nsnumber/stringvalue.md) — The number object’s value expressed as a human-readable string.

### Comparing NSNumber Objects

- [`compare(_:)`](nsnumber/compare(__)~fdc881.md) — Returns an `NSComparisonResult` value that indicates whether the number object’s value is greater than, equal to, or less than a given number.
- [`isEqual(to:)`](nsnumber/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether the number object’s value and a given number are equal.

### Number Validation

- [`NSDecimalIsNotANumber(_:)`](nsdecimalisnotanumber(__)~f15fdc.md) — Returns a Boolean that indicates whether a given decimal contains a valid number.

### Initializers

- [`init(bool:)`](nsnumber/init(bool_)~74f427.md)
- [`init(char:)`](nsnumber/init(char_)~6758f2.md)
- [`init(coder:)`](nsnumber/init(coder_)~4dd5ba.md)
- [`init(double:)`](nsnumber/init(double_)~0320ec.md)
- [`init(float:)`](nsnumber/init(float_)~8b0385.md)
- [`init(int:)`](nsnumber/init(int_)~7a9489.md)
- [`init(integer:)`](nsnumber/init(integer_)~708c46.md)
- [`init(longLong:)`](nsnumber/init(longlong_)~fb3811.md)
- [`init(short:)`](nsnumber/init(short_)~8e021e.md)
- [`init(unsignedChar:)`](nsnumber/init(unsignedchar_)~f77177.md)
- [`init(unsignedInt:)`](nsnumber/init(unsignedint_)~520b55.md)
- [`init(unsignedInteger:)`](nsnumber/init(unsignedinteger_)~cce062.md)
- [`init(unsignedLongLong:)`](nsnumber/init(unsignedlonglong_)~8e062b.md)
- [`init(unsignedShort:)`](nsnumber/init(unsignedshort_)~0d57ac.md)

### Default Implementations

- [ExpressibleByBooleanLiteral Implementations](nsnumber/expressiblebybooleanliteral-implementations.md)
- [ExpressibleByFloatLiteral Implementations](nsnumber/expressiblebyfloatliteral-implementations.md)
- [ExpressibleByIntegerLiteral Implementations](nsnumber/expressiblebyintegerliteral-implementations.md)

## Relationships

### Inherits From

- [`NSValue`](nsvalue.md) — A simple container for a single C or Objective-C data item.

### Inherited By

- [`NSDecimalNumber`](nsdecimalnumber.md) — An object for representing and performing arithmetic on base-10 numbers.

### Conforms To

- [`CKRecordValue`](../cloudkit/ckrecordvalue-c.protocol.md) — The protocol that provides strong type-checking for objects that the CloudKit framework stores on the server.
- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByBooleanLiteral`](../swift/expressiblebybooleanliteral.md) — A type that can be initialized with the Boolean literals `true` and `false`.
- [`ExpressibleByFloatLiteral`](../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFetchRequestResult`](../coredata/nsfetchrequestresult.md) — An abstract protocol used with parameterized fetch requests.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
