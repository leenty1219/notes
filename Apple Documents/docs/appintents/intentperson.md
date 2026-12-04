---
title: "IntentPerson"
path: /documentation/appintents/intentperson
url: https://developer.apple.com/documentation/appintents/intentperson
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPerson

*Structure*

Information that identifies a person participating in an intents-based interaction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentPerson
```

## Mentioned in

- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)
- [Providing contextual cues to Apple Intelligence and Siri](providing-contextual-cues-to-apple-intelligence-and-siri.md)
- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md)

## Topics

### Creating a contact

- [`init(identifier:name:handle:aliases:isMe:image:)`](intentperson/init(identifier_name_handle_aliases_isme_image_)~2fc975.md)

### Getting the person’s name

- [`name`](intentperson/name-swift.property.md) — The name of this `IntentPerson`
- [`IntentPerson.Name`](intentperson/name-swift.enum.md) — A type that stores name-related information for a person.

### Getting identifying information

- [`handle`](intentperson/handle-swift.property.md) — The primary `Handle` used to contact this `IntentPerson`
- [`aliases`](intentperson/aliases.md) — Other secondary `Handle`s used to contact this `IntentPerson`, if any
- [`isMe`](intentperson/isme.md) — Whether this `IntentPerson` represents the owner of the device
- [`image`](intentperson/image.md) — An image representing this `IntentPerson`
- [`IntentPerson.Handle`](intentperson/handle-swift.struct.md) — A type that describes a single way to contact a person.
- [`IntentPerson.ParameterMode`](intentperson/parametermode.md) — The type of interface to show when someone chooses a parameter that contains information about a person.

### Getting person-related identifiers

- [`identifier`](intentperson/identifier-swift.property.md)
- [`IntentPerson.Identifier`](intentperson/identifier-swift.enum.md) — A type that manages a unique identifier for a person.

### Initializers

- [`init(handle:)`](intentperson/init(handle_)~2f6022.md) — Initializes an `IntentPerson` from a raw handle, like a phone number or an email address. Use this initializer when the value is not linked to a known contact.

### Type Aliases

- [`IntentPerson.Specification`](intentperson/specification.md)
- [`IntentPerson.UnwrappedType`](intentperson/unwrappedtype.md)
- [`IntentPerson.ValueType`](intentperson/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](intentperson/defaultresolverspecification.md)

### Default Implementations

- [Transferable Implementations](intentperson/transferable-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`IntentValueConvertible`](intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Transferable`](../coretransferable/transferable.md) — A protocol that describes how a type interacts with transport APIs such as drag and drop or copy and paste.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.
