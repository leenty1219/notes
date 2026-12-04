---
title: "InstanceDisplayRepresentable"
path: /documentation/appintents/instancedisplayrepresentable
url: https://developer.apple.com/documentation/appintents/instancedisplayrepresentable
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# InstanceDisplayRepresentable

*Protocol*

An interface for providing the visual representation for an instance of a specific type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol InstanceDisplayRepresentable : CustomLocalizedStringResourceConvertible
```

## Topics

### Providing the visual content

- [`displayRepresentation`](instancedisplayrepresentable/displayrepresentation.md) — The visual elements to display when presenting an instance of the type.

### Providing a localized description

- [`localizedStringResource`](instancedisplayrepresentable/localizedstringresource.md) — A resource that helps provide a description of this instance.

### Default Implementations

- [CustomLocalizedStringResourceConvertible Implementations](instancedisplayrepresentable/customlocalizedstringresourceconvertible-implementations.md)

## Relationships

### Inherits From

- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.

### Inherited By

- [`AppEntity`](appentity.md) — An interface for making a custom type or app-specific concept discoverable by Apple Intelligence and experiences like Siri or the Shortcuts app.
- [`AssistantEntity`](assistantentity.md) — An app entity that Apple Intelligence can discover to fulfill a person’s request.
- [`AssistantSchemaEntity`](assistantschemaentity.md)
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`FileEntity`](fileentity.md) — An entity that refers to a document or other file.
- [`IndexedEntity`](indexedentity.md) — An interface that allows you to include an entity in your app’s Spotlight index.
- [`OwnershipProvidingEntity`](ownershipprovidingentity.md) — A type that provides the system with ownership and sharing context for an app entity.
- [`SetFocusFilterIntent`](setfocusfilterintent.md) — An interface for providing an app intent that you use to adapt your app’s behavior when Focus changes.
- [`StartWorkoutIntent`](startworkoutintent.md) — An App Intent for starting a workout.
- [`SyncableEntity`](syncableentity.md) — An interface that indicates your entity has an identifier that’s consistent across devices.
- [`TransientAppEntity`](transientappentity.md) — A type that represents a transient model object which exposes its interface to App Intents via properties. Note that `TransientAppEntity` types are not meant to be queried.
- [`URLRepresentableEntity`](urlrepresentableentity.md) — An interface you apply to an app entity type so the system can handle it like a universal link.
- [`UniqueAppEntity`](uniqueappentity.md) — An AppEntity subtype for entities that only have a single instance.

### Conforming Types

- [`IntentCurrencyAmount`](intentcurrencyamount.md) — An amount of money to transfer during a financial transaction.
- [`IntentFile`](intentfile.md) — An interface for providing an app entity that represents an on-disk file or file-based resource.
- [`IntentPaymentMethod`](intentpaymentmethod.md) — Information about a form of payment supported by your app.
- [`IntentPerson`](intentperson.md) — Information that identifies a person participating in an intents-based interaction.
- [`SystemShortcut`](systemshortcut.md) — An opaque reference to a user-configured action for use in a widget button.

## See Also

### Data representations

- [`DisplayRepresentation`](displayrepresentation.md) — A type that describes the user interface presentation of a custom type.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.
- [`TypeDisplayRepresentation`](typedisplayrepresentation.md) — A type that describes the user interface presentation of a custom type.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
