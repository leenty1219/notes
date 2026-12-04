---
title: "IntentValueRepresentation"
path: /documentation/appintents/intentvaluerepresentation
url: https://developer.apple.com/documentation/appintents/intentvaluerepresentation
kind: struct
module: App Intents
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# IntentValueRepresentation

*Structure*

A transfer representation that enables bidirectional conversion between app entities and system intent values.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
struct IntentValueRepresentation<Item, IntentValue> where Item : Transferable, IntentValue : _IntentValue, IntentValue : Sendable
```

## Mentioned in

- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)
- [Providing contextual cues to Apple Intelligence and Siri](providing-contextual-cues-to-apple-intelligence-and-siri.md)

## Overview

`IntentValueRepresentation` bridges the gap between your custom `AppEntity` types and system-provided intent values (like `IntentPerson`, `PlaceDescriptor`, and other `_SystemIntentValue` types).

## Export and Import

You can create a representation that supports export only, import only, or both:

```swift
// Export only
ValueRepresentation(
    exporting: { entity in
        IntentPerson(name: .displayName(entity.name))
    }
)

// Import only
ValueRepresentation(
    importing: { person in
        ContactEntity(name: person.name.displayString)
    }
)

// Bidirectional
ValueRepresentation(
    exporting: { entity in
        IntentPerson(name: .displayName(entity.name))
    },
    importing: { person in
        ContactEntity(name: person.name.displayString)
    }
)
```

## Key Path-Based Export

For entities that directly contain a system intent value property, you can use a simplified key path syntax:

```swift
struct LocationEntity: TransientAppEntity, Transferable {
    @Property
    var place: PlaceDescriptor

    static var transferRepresentation: some TransferRepresentation {
        ValueRepresentation(exporting: \.place)
    }
}
```

## Topics

### Initializers

- [`init(exporting:)`](intentvaluerepresentation/init(exporting_)-2woe8~ee2204.md) — Creates a value representation that exports an entity to a system intent value.
- [`init(exporting:)`](intentvaluerepresentation/init(exporting_)-7wi2e~883f93.md) — Creates a value representation that exports an entity to an `IntentPerson`.
- [`init(exporting:importing:)`](intentvaluerepresentation/init(exporting_importing_)-4zz9c~460404.md) — Creates a value representation that supports bidirectional conversion between an entity and a system intent value.
- [`init(exporting:importing:)`](intentvaluerepresentation/init(exporting_importing_)-550j7~6869f7.md) — an entity and an `IntentPerson`.
- [`init(importing:)`](intentvaluerepresentation/init(importing_)-6jio8~f83bbb.md) — Creates a value representation that imports an `IntentPerson` into an entity.
- [`init(importing:)`](intentvaluerepresentation/init(importing_)-7cl3z~9a1677.md) — Creates a value representation that imports a system intent value into an entity.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TransferRepresentation`](../coretransferable/transferrepresentation.md) — A declarative description of the process of importing and exporting a transferable item.
