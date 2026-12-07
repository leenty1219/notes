---
title: "DisplayRepresentable"
path: /documentation/appintents/displayrepresentable
url: https://developer.apple.com/documentation/appintents/displayrepresentable
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# DisplayRepresentable

*Protocol*

An interface for providing a dynamic visual representation of a specific type and instances of that type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol DisplayRepresentable : InstanceDisplayRepresentable, TypeDisplayRepresentable
```

## Mentioned in

- [Making app entities available in Spotlight](making-app-entities-available-in-spotlight.md)

## Relationships

### Inherits From

- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

### Inherited By

- [`AppEntity`](appentity.md) — An interface for making a custom type or app-specific concept discoverable by Apple Intelligence and experiences like Siri or the Shortcuts app.
- [`AssistantEntity`](assistantentity.md) — An app entity that Apple Intelligence can discover to fulfill a person’s request.
- [`AssistantSchemaEntity`](assistantschemaentity.md)
- [`FileEntity`](fileentity.md) — An entity that refers to a document or other file.
- [`IndexedEntity`](indexedentity.md) — An interface that allows you to include an entity in your app’s Spotlight index.
- [`OwnershipProvidingEntity`](ownershipprovidingentity.md) — A type that provides the system with ownership and sharing context for an app entity.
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
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.
- [`TypeDisplayRepresentation`](typedisplayrepresentation.md) — A type that describes the user interface presentation of a custom type.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
