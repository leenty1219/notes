---
title: "CNPostalAddressFormatterStyle"
path: /documentation/contacts/cnpostaladdressformatterstyle
url: https://developer.apple.com/documentation/contacts/cnpostaladdressformatterstyle
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNPostalAddressFormatterStyle

*Enumeration*

Constants for postal formatting styles.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNPostalAddressFormatterStyle
```

## Topics

### Styles

- [`CNPostalAddressFormatterStyle.mailingAddress`](cnpostaladdressformatterstyle/mailingaddress.md) — A style that combines the postal address components into a multi-line mailing address.

### Initializers

- [`init(rawValue:)`](cnpostaladdressformatterstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying the formatting style

- [`style`](cnpostaladdressformatter/style.md) — The style to apply when formatting strings.
