---
title: "PersonNameComponents"
path: /documentation/foundation/personnamecomponents
url: https://developer.apple.com/documentation/foundation/personnamecomponents
kind: struct
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PersonNameComponents

*Structure*

The separate parts of a person’s name, allowing locale-aware formatting.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct PersonNameComponents
```

## Topics

### Creating Person Name Components

- [`init()`](personnamecomponents/init().md) — Initializes a new person name components structure.

### Accessing Person Name Components

- [`namePrefix`](personnamecomponents/nameprefix.md) — The portion of a name’s full form of address that precedes the name itself.
- [`givenName`](personnamecomponents/givenname.md) — Name bestowed upon an individual to differentiate them from other members of a group that share a family name.
- [`middleName`](personnamecomponents/middlename.md) — Secondary name bestowed upon an individual to differentiate them from others that have the same given name.
- [`familyName`](personnamecomponents/familyname.md) — Name bestowed upon an individual to denote membership in a group or family.
- [`nameSuffix`](personnamecomponents/namesuffix.md) — The portion of a name’s full form of address that follows the name itself.
- [`nickname`](personnamecomponents/nickname.md) — Name substituted for the purposes of familiarity.
- [`phoneticRepresentation`](personnamecomponents/phoneticrepresentation.md) — The phonetic representation name components of the receiver.

### Formatting Person Name Components

- [`formatted()`](personnamecomponents/formatted().md) — Generates a locale-aware string representation of an instance of person name components using the default format style.
- [`formatted(_:)`](personnamecomponents/formatted(__)~a4aaa2.md) — Generates a locale-aware string representation of an instance of person name components using the provided format style.
- [`PersonNameComponents.FormatStyle`](personnamecomponents/formatstyle.md) — A type used to format a person’s name with a style appropriate for the given locale.

### Using Reference Types

- [`NSPersonNameComponents`](nspersonnamecomponents.md) — An object that manages the separate parts of a person’s name to allow locale-aware formatting.

### Structures

- [`PersonNameComponents.AttributedStyle`](personnamecomponents/attributedstyle.md)
- [`PersonNameComponents.ParseStrategy`](personnamecomponents/parsestrategy.md)

### Initializers

- [`init(_:)`](personnamecomponents/init(__)~00a2b9.md) — Creates a person name components object from a given string.
- [`init(_:strategy:)`](personnamecomponents/init(__strategy_)~7ee167.md) — Creates a person name components object from a given string by applying the provided parsing strategy.
- [`init(namePrefix:givenName:middleName:familyName:nameSuffix:nickname:phoneticRepresentation:)`](personnamecomponents/init(nameprefix_givenname_middlename_familyname_namesuffix_nickname_phoneticrepresentation_)~4e17e5.md)

### Type Aliases

- [`PersonNameComponents.Specification`](personnamecomponents/specification.md)
- [`PersonNameComponents.UnwrappedType`](personnamecomponents/unwrappedtype.md)
- [`PersonNameComponents.ValueType`](personnamecomponents/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](personnamecomponents/defaultresolverspecification.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomLocalizedStringResourceConvertible`](customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DisplayRepresentable`](../appintents/displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`InstanceDisplayRepresentable`](../appintents/instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`IntentValueConvertible`](../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](../appintents/typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Names

- [`PersonNameComponentsFormatter`](personnamecomponentsformatter.md) — A formatter that provides localized representations of the components of a person’s name.
