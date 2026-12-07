---
title: "StaticDisplayRepresentable"
path: /documentation/appintents/staticdisplayrepresentable
url: https://developer.apple.com/documentation/appintents/staticdisplayrepresentable
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# StaticDisplayRepresentable

*Protocol*

An interface for providing a static visual representation of a specific type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol StaticDisplayRepresentable : CaseDisplayRepresentable, TypeDisplayRepresentable
```

## Relationships

### Inherits From

- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

### Inherited By

- [`AppEnum`](appenum.md) — An interface to express that a custom type has a predefined, static set of values.
- [`AppUnionValueCasesProviding`](appunionvaluecasesproviding.md) — A protocol for the cases enumeration of an `AppUnionValue`.
- [`AssistantEnum`](assistantenum.md) — A value that Apple Intelligence and Siri use to fulfill a person’s request.
- [`AssistantSchemaEnum`](assistantschemaenum.md)
- [`URLRepresentableEnum`](urlrepresentableenum.md) — An interface you apply to an app enum type so the system can handle it like a universal link.

### Conforming Types

- [`StringSearchScope`](stringsearchscope.md) — Constants that describe the types of content your app includes in search results when the search criteria is a string.
- [`VideoCategory`](videocategory.md)

## See Also

### Data representations

- [`DisplayRepresentation`](displayrepresentation.md) — A type that describes the user interface presentation of a custom type.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.
- [`TypeDisplayRepresentation`](typedisplayrepresentation.md) — A type that describes the user interface presentation of a custom type.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
