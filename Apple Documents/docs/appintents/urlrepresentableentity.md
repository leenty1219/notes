---
title: "URLRepresentableEntity"
path: /documentation/appintents/urlrepresentableentity
url: https://developer.apple.com/documentation/appintents/urlrepresentableentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# URLRepresentableEntity

*Protocol*

An interface you apply to an app entity type so the system can handle it like a universal link.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol URLRepresentableEntity : AppEntity, CustomURLRepresentationParameterConvertible
```

## Mentioned in

- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md)

## Overview

If your app already supports universal links for content, use this protocol to express your app entity types as URLs. When your app entity supports this protocol, the system can use the provided URL to refer to the item. For example, when an [`OpenIntent`](openintent.md) type contains the entity, the system can open the item by sending the entity’s URL to your app’s URL handling code. Having a URL representation for your app entity also makes it easier to share the contents of that entity with Siri, Shortcuts, and other system features.

> **Important**
>
> This protocol requires your app to support universal links. You can’t use this protocol with a custom URL scheme or other approaches. For information about how to add support for universal links, see [Allowing apps and websites to link to your content](../xcode/allowing-apps-and-websites-to-link-to-your-content.md).

Construct URLs using static text and the content of properties in your app entity. For information on how to create the URL representation, see [`EntityURLRepresentation`](entityurlrepresentation.md).

## Topics

### Type Aliases

- [`URLRepresentableEntity.URLRepresentation`](urlrepresentableentity/urlrepresentation-swift.typealias.md) — The type that provides the URL for the app entity.

### Type Properties

- [`urlRepresentation`](urlrepresentableentity/urlrepresentation-swift.type.property.md) — The URL representation of the app entity.

## Relationships

### Inherits From

- [`AppEntity`](appentity.md) — An interface for making a custom type or app-specific concept discoverable by Apple Intelligence and experiences like Siri or the Shortcuts app.
- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`CustomURLRepresentationParameterConvertible`](customurlrepresentationparameterconvertible.md) — An interface that allows a type to express its contents in a URL representation.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Universal link navigation

- [`EntityURLRepresentation`](entityurlrepresentation.md) — The type that provides the URL for an app entity.
- [`CustomURLRepresentationParameterConvertible`](customurlrepresentationparameterconvertible.md) — An interface that allows a type to express its contents in a URL representation.
