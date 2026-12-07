---
title: "IntentPerson.ParameterMode"
path: /documentation/appintents/intentperson/parametermode
url: https://developer.apple.com/documentation/appintents/intentperson/parametermode
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPerson.ParameterMode

*Enumeration*

The type of interface to show when someone chooses a parameter that contains information about a person.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum ParameterMode
```

## Topics

### Getting the interface type

- [`IntentPerson.ParameterMode.contact`](parametermode/contact.md) — The parameter shows an interface allowing the user to pick a contact
- [`IntentPerson.ParameterMode.email`](parametermode/email.md) — The parameter shows an interface allowing the user to pick an email
- [`IntentPerson.ParameterMode.emailOrPhone`](parametermode/emailorphone.md) — The parameter shows an interface allowing the user to pick an email or phone number
- [`IntentPerson.ParameterMode.phone`](parametermode/phone.md) — The parameter shows an interface allowing the user to pick a phone number

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.

## See Also

### Getting identifying information

- [`handle`](handle-swift.property.md) — The primary `Handle` used to contact this `IntentPerson`
- [`aliases`](aliases.md) — Other secondary `Handle`s used to contact this `IntentPerson`, if any
- [`isMe`](isme.md) — Whether this `IntentPerson` represents the owner of the device
- [`image`](image.md) — An image representing this `IntentPerson`
- [`IntentPerson.Handle`](handle-swift.struct.md) — A type that describes a single way to contact a person.
