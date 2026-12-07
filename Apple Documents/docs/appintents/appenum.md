---
title: "AppEnum"
path: /documentation/appintents/appenum
url: https://developer.apple.com/documentation/appintents/appenum
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppEnum

*Protocol*

An interface to express that a custom type has a predefined, static set of values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol AppEnum : AppValue, StaticDisplayRepresentable, RawRepresentable where Self.RawValue : LosslessStringConvertible
```

## Mentioned in

- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md)
- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)
- [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md)
- [Getting started with the App Intents framework](getting-started-with-the-app-intents-framework.md)

## Overview

When you want an app intent parameter or app entity property to have a fixed set of values, set the type of the underlying property to one that adopts the `AppEnum` protocol. In custom code, you use enumerations to limit the number of values available to a property of that type. For example, a fitness app might specify the available workout types using an enumeration instead of a string, because the enumeration requires someone to choose only known values. The `AppEnum` protocol adds metadata that Siri and other system features require to interact with your enumeration or custom type.

Add the `AppEnum` protocol to an existing enumeration or type you plan to use in an app intent or app entity. For best results, base your enumeration on a type that’s easily convertible to a string such as the [`String`](../swift/string.md) or [`Int`](../swift/int.md) type.

The `AppEnum` protocol adds conformance to several other protocols to your type, including the [`TypeDisplayRepresentable`](typedisplayrepresentable.md) and [`CaseDisplayRepresentable`](casedisplayrepresentable.md) protocols. You’re responsible for implementing these protocols and providing descriptions of your type and each of the cases it contains. The following example shows an enumeration that a workout app uses to specify the available activities. The implementations of the [`typeDisplayRepresentation`](typedisplayrepresentable/typedisplayrepresentation.md) and [`caseDisplayRepresentations`](casedisplayrepresentable/casedisplayrepresentations.md) properties provide the protocol-mandated descriptions of the type and each activity. The system uses your descriptions in dialogs and to resolve parameters more quickly.

```swift
enum ActivityStyle: String, AppEnum {
    case biking
    case equestrian
    case hiking
    case jogging
    case crossCountrySkiing
    case snowshoeing

    // Describe the overall type.
    static var typeDisplayRepresentation: TypeDisplayRepresentation {
        TypeDisplayRepresentation(
            name: LocalizedStringResource("Activity style", table: "AppIntents"),
            numericFormat: LocalizedStringResource("\(placeholder: .int) data", table: "AppIntents"))
    }

    // Describe the individual cases.
    static var caseDisplayRepresentations: [Self: DisplayRepresentation] = [
        .biking: DisplayRepresentation(title: "Biking", subtitle: "Mountain bike ride"),
        .equestrian: DisplayRepresentation(title: "Equestrian", subtitle: "Equestrian sports"),
        .hiking: DisplayRepresentation(title: "Hiking", subtitle: "A lengthy outdoor walk"),
        .jogging: DisplayRepresentation(title: "Jogging", subtitle: "A gentle run"),
        .crossCountrySkiing: DisplayRepresentation(title: "Skiing", subtitle: "Cross-country skiing"),
        .snowshoeing: DisplayRepresentation(title: "Snowshoeing", subtitle: "Walking in the snow")
    ]
}
```

> **Note**
>
> Don’t adopt the [`AppEntity`](appentity.md) and `AppEnum` protocols in the same type. An app entity type represents data that can change dynamically, whereas an `AppEnum` represents static data that doesn’t change.

## Topics

### Resolving the type

- [`defaultResolverSpecification`](appenum/defaultresolverspecification.md)

### URL representation

- [`EnumURLRepresentation`](enumurlrepresentation.md) — The type that provides the URL for an app enum.

## Relationships

### Inherits From

- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

### Inherited By

- [`AppUnionValueCasesProviding`](appunionvaluecasesproviding.md) — A protocol for the cases enumeration of an `AppUnionValue`.
- [`AssistantEnum`](assistantenum.md) — A value that Apple Intelligence and Siri use to fulfill a person’s request.
- [`AssistantSchemaEnum`](assistantschemaenum.md)
- [`URLRepresentableEnum`](urlrepresentableenum.md) — An interface you apply to an app enum type so the system can handle it like a universal link.

### Conforming Types

- [`StringSearchScope`](stringsearchscope.md) — Constants that describe the types of content your app includes in search results when the search criteria is a string.
- [`VideoCategory`](videocategory.md)
