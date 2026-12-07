---
title: "URLRepresentableEnum"
path: /documentation/appintents/urlrepresentableenum
url: https://developer.apple.com/documentation/appintents/urlrepresentableenum
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# URLRepresentableEnum

*Protocol*

An interface you apply to an app enum type so the system can handle it like a universal link.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol URLRepresentableEnum : AppEnum, CustomURLRepresentationParameterConvertible
```

## Overview

If your app already supports universal links for content, use this protocol to express your app enum types as URLs. When your app enum supports this protocol, the system can use the provided URL to refer to the item. Having a URL representation for your app entity also makes it easier to share the contents of that entity with Siri, Shortcuts, and other system features.

> **Important**
>
> This protocol requires your app to support universal links. You can’t use this protocol with a custom URL scheme or other approaches. For information about how to add support for universal links, see [Allowing apps and websites to link to your content](../xcode/allowing-apps-and-websites-to-link-to-your-content.md).

Construct URLs using static text and the value of your app enum. For more information on how to create the URL representation, see [`EnumURLRepresentation`](enumurlrepresentation.md).

## Topics

### Type Aliases

- [`URLRepresentableEnum.URLRepresentation`](urlrepresentableenum/urlrepresentation-swift.typealias.md) — The type that provides the URL for the app enum.

### Type Properties

- [`urlRepresentation`](urlrepresentableenum/urlrepresentation-swift.type.property.md) — The URL representation of the app enum.

## Relationships

### Inherits From

- [`AppEnum`](appenum.md) — An interface to express that a custom type has a predefined, static set of values.
- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`CustomURLRepresentationParameterConvertible`](customurlrepresentationparameterconvertible.md) — An interface that allows a type to express its contents in a URL representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Universal link navigation

- [`EnumURLRepresentation`](enumurlrepresentation.md) — The type that provides the URL for an app enum.
- [`CustomURLRepresentationParameterConvertible`](customurlrepresentationparameterconvertible.md) — An interface that allows a type to express its contents in a URL representation.
