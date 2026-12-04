---
title: "EnvironmentObject"
path: /documentation/swiftui/environmentobject
url: https://developer.apple.com/documentation/swiftui/environmentobject
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EnvironmentObject

*Structure*

A property wrapper type for an observable object that a parent or ancestor view supplies.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @frozen @propertyWrapper @preconcurrency struct EnvironmentObject<ObjectType> where ObjectType : ObservableObject
```

## Overview

An environment object invalidates the current view whenever the observable object that conforms to [`ObservableObject`](../combine/observableobject.md) changes. If you declare a property as an environment object, be sure to set a corresponding model object on an ancestor view by calling its [`environmentObject(_:)`](view/environmentobject(__)~7e77ab.md) modifier.

> **Note**
>
> If your observable object conforms to the [`Observable`](../observation/observable.md) protocol, use [`Environment`](environment.md) instead of `EnvironmentObject` and set the model object in an ancestor view by calling its [`environment(_:)`](view/environment(__)~d9371e.md) or [`environment(_:_:)`](view/environment(____)~291b45.md) modifiers.

## Topics

### Creating an environment object

- [`init()`](environmentobject/init().md) — Creates an environment object.

### Getting the value

- [`wrappedValue`](environmentobject/wrappedvalue.md) — The underlying value referenced by the environment object.
- [`projectedValue`](environmentobject/projectedvalue.md) — A projection of the environment object that creates bindings to its properties using dynamic member lookup.
- [`EnvironmentObject.Wrapper`](environmentobject/wrapper.md) — A wrapper of the underlying environment object that can create bindings to its properties using dynamic member lookup.

## Relationships

### Conforms To

- [`DynamicProperty`](dynamicproperty.md) — An interface for a stored variable that updates an external property of a view.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Distributing model data throughout your app

- [`environmentObject(_:)`](view/environmentobject(__)~7e77ab.md) — Supplies an observable object to a view’s hierarchy.
- [`environmentObject(_:)`](scene/environmentobject(__)~7e77ab.md) — Supplies an `ObservableObject` to a view subhierarchy.
