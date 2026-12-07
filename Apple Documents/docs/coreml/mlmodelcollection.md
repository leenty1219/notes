---
title: "MLModelCollection"
path: /documentation/coreml/mlmodelcollection
url: https://developer.apple.com/documentation/coreml/mlmodelcollection
kind: class
module: Core ML
platforms: "iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)"
---

# MLModelCollection

*Class*

A set of Core ML models from a model deployment.

**Availability:** iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)

```swift
class MLModelCollection
```

## Overview

Use a model collection to access the models from a Core ML Model Deployment. For example, you can use a model collection to replace one or more of your app’s built-in models with a newer version.

To access the newest model collection from a deployment, call the [`beginAccessingModelCollectionWithIdentifier:completionHandler:`](mlmodelcollection/beginaccessingmodelcollectionwithidentifier_completionhandler_~fc45fd.md) type method. Your app can also get a notification when Core ML receives an update to a model collection (see [`didChangeNotification`](mlmodelcollection/didchangenotification.md)).

## Topics

### Accessing a model collection

- [`endAccessing(identifier:)`](mlmodelcollection/endaccessing(identifier_)~8651c6.md) — Terminates access to a model collection. *(deprecated)*

### Identifying a model collection

- [`identifier`](mlmodelcollection/identifier.md) — The name of the model collection, unique to the development team. *(deprecated)*
- [`deploymentID`](mlmodelcollection/deploymentid.md) — The unique identifier of the model collection’s deployment. *(deprecated)*

### Retreiving models from a collection

- [`entries`](mlmodelcollection/entries.md) — A dictionary of model entries keyed to the models’ identifiers. *(deprecated)*
- [`MLModelCollection.Entry`](mlmodelcollection/entry.md) — A model and its identifier within a model collection. *(deprecated)*

### Registering for model collection updates

- [`didChangeNotification`](mlmodelcollection/didchangenotification.md) — The notification the framework sends when it receives an update to a model collection. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
