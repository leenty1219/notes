---
title: "CBManagerAuthorization"
path: /documentation/corebluetooth/cbmanagerauthorization
url: https://developer.apple.com/documentation/corebluetooth/cbmanagerauthorization
kind: enum
module: Core Bluetooth
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CBManagerAuthorization

*Enumeration*

The current authorization state of a Core Bluetooth manager.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum CBManagerAuthorization
```

## Topics

### Authorization States

- [`CBManagerAuthorization.allowedAlways`](cbmanagerauthorization/allowedalways.md) — A state that indicates the user has authorized Bluetooth at any time.
- [`CBManagerAuthorization.denied`](cbmanagerauthorization/denied.md) — A state that indicates the user explicitly denied Bluetooth access for this app.
- [`CBManagerAuthorization.notDetermined`](cbmanagerauthorization/notdetermined.md) — A state that indicates the user has yet to authorize Bluetooth for this app.
- [`CBManagerAuthorization.restricted`](cbmanagerauthorization/restricted.md) — A state that indicates this app isn’t authorized to use Bluetooth.

### Initializers

- [`init(rawValue:)`](cbmanagerauthorization/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining Authorization State

- [`authorization`](cbmanager/authorization-swift.type.property.md) — The current authorization status for using Bluetooth.
