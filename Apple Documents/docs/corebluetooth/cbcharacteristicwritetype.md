---
title: "CBCharacteristicWriteType"
path: /documentation/corebluetooth/cbcharacteristicwritetype
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristicwritetype
kind: enum
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBCharacteristicWriteType

*Enumeration*

Values representing the possible write types to a characteristic’s value.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum CBCharacteristicWriteType
```

## Overview

Characteristic write types have corresponding restrictions on the length of the data that you can write to a characteristic’s value. For the [`CBCharacteristicWriteType.withResponse`](cbcharacteristicwritetype/withresponse.md) write type’s restrictions, see the Bluetooth 4.0 specification, Volume 3, Part G, Sections 4.9.3–4. For the [`CBCharacteristicWriteType.withoutResponse`](cbcharacteristicwritetype/withoutresponse.md) write type restrictions, see the Bluetooth 4.0 specification, Volume 3, Part G, Sections 4.9.1–2.

> **Tip**
>
>  When you write with a response, you can write a characteristic value that’s longer than permitted when you write without a response.

## Topics

### Write Types

- [`CBCharacteristicWriteType.withResponse`](cbcharacteristicwritetype/withresponse.md) — Write a characteristic value, with a response from the peripheral to indicate whether the write was successful.
- [`CBCharacteristicWriteType.withoutResponse`](cbcharacteristicwritetype/withoutresponse.md) — Write a characteristic value, without any response from the peripheral to indicate whether the write was successful.

### Initializers

- [`init(rawValue:)`](cbcharacteristicwritetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Writing Characteristic and Descriptor Values

- [`writeValue(_:for:type:)`](cbperipheral/writevalue(__for_type_)~0dba7d.md) — Writes the value of a characteristic.
- [`writeValue(_:for:)`](cbperipheral/writevalue(__for_)~5c8a4f.md) — Writes the value of a characteristic descriptor.
- [`maximumWriteValueLength(for:)`](cbperipheral/maximumwritevaluelength(for_)~37687a.md) — The maximum amount of data, in bytes, you can send to a characteristic in a single write type.
