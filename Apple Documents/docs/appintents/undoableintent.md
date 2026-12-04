---
title: "UndoableIntent"
path: /documentation/appintents/undoableintent
url: https://developer.apple.com/documentation/appintents/undoableintent
kind: protocol
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# UndoableIntent

*Protocol*

An interface you use to register undoable actions in your app intent code.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol UndoableIntent : SystemIntent
```

## Mentioned in

- [Creating your first app intent](creating-your-first-app-intent.md)

## Overview

Add support for this protocol if your app intent performs a task that someone might want to undo from your app’s interface. This protocol provides access to an instance of the [`UndoManager`](../foundation/undomanager.md) type suitable for use in your app intent’s code. You can use this undo manager from either your app or an app extension you use to run app intents.

For more information about adding undo support to your code, see the [`UndoManager`](../foundation/undomanager.md) type.

## Topics

### Getting the undo manager

- [`undoManager`](undoableintent/undomanager.md) — The undo manager you use to register undo actions for your app intents.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Add-on behaviors

- [`CancellableIntent`](cancellableintent.md) — An interface to support the graceful cancellation of your app intent’s task.
- [`LongRunningIntent`](longrunningintent.md) — An interface you use to extend the background execution time of an app intent that performs a long-running task.
- [`PredictableIntent`](predictableintent.md) — An interface that indicates the system can suggest the intent as a potential action to run.
- [`IntentPrediction`](intentprediction.md) — A prediction for an app intent that the system might display to someone when it’s relevant.
