---
title: "NSUUID"
path: /documentation/foundation/nsuuid
url: https://developer.apple.com/documentation/foundation/nsuuid
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUUID

*Class*

A universally unique value that can be used to identify types, interfaces, and other items.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSUUID
```

## Overview

In Swift, this object bridges to [`UUID`](nsuuid/uuid.md); use [`NSUUID`](nsuuid.md) when you need reference semantics or other Foundation-specific behavior.

UUIDs (Universally Unique Identifiers), also known as GUIDs (Globally Unique Identifiers) or IIDs (Interface Identifiers), are 128-bit values. UUIDs created by `NSUUID` conform to RFC 4122 version 4 and are created with random bytes.

The standard format for UUIDs represented in ASCII is a string punctuated by hyphens, for example `68753A44-4D6F-1226-9C60-0050E4C00067`. The hex representation looks, as you might expect, like a list of numerical values preceded by 0x. For example, `0xD7`, `0x36`, `0x95`, `0x0A`, `0x4D`, `0x6E`, `0x12`, `0x26`, `0x80`, `0x3A`, `0x00`, `0x50`, `0xE4`, `0xC0`, `0x00`, `0x67`. Because a UUID is expressed simply as an array of bytes, there are no endianness considerations for different platforms.

The `NSUUID` class is *not* toll-free bridged with CoreFoundation’s [`CFUUID`](../corefoundation/cfuuid.md). Use UUID strings to convert between `CFUUIDRef` and `NSUUID`, if needed. Two `NSUUID` objects are not guaranteed to be comparable by pointer value (as [`CFUUID`](../corefoundation/cfuuid.md) is); use [`isEqual(_:)`](../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) to compare two `NSUUID` instances.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`UUID`](nsuuid/uuid.md) structure, which bridges to the [`NSUUID`](nsuuid.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating UUIDs

- [`init()`](nsuuid/init().md) — Initializes a new UUID with RFC 4122 version 4 random bytes.
- [`init(uuidString:)`](nsuuid/init(uuidstring_)-8t9n3~d49f84.md) — Initializes a new UUID with the formatted string.
- [`init(uuidBytes:)`](nsuuid/init(uuidbytes_)-2p4d5~cd02ff.md) — Initializes a new UUID with the given bytes.

### Get UUID Values

- [`getBytes(_:)`](nsuuid/getbytes(__)~e59983.md) — Returns the UUID as bytes.
- [`uuidString`](nsuuid/uuidstring.md) — The UUID as a string.

### Initializers

- [`init(UUIDBytes:)`](nsuuid/init(uuidbytes_)-4fntq~f8cb27.md)
- [`init(UUIDString:)`](nsuuid/init(uuidstring_)-8kcx~197e11.md)
- [`init(coder:)`](nsuuid/init(coder_)~4dd5ba.md)

### Instance Methods

- [`compare(_:)`](nsuuid/compare(__)~fdc881.md) — Compares the receiver to another NSUUID in constant time.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
