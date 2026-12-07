---
title: "DynamicProperty"
path: /documentation/swiftui/dynamicproperty
url: https://developer.apple.com/documentation/swiftui/dynamicproperty
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# DynamicProperty

*Protocol*

An interface for a stored variable that updates an external property of a view.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol DynamicProperty
```

## Overview

The view gives values to these properties prior to recomputing the view’s [`body`](view/body-8kl5o.md).

## Topics

### Updating the value

- [`update()`](dynamicproperty/update().md) — Updates the underlying value of the stored value.

## Relationships

### Conforming Types

- [`AccessibilityFocusState`](accessibilityfocusstate.md) — A property wrapper type that can read and write a value that SwiftUI updates as the focus of any active accessibility technology, such as VoiceOver, changes.
- [`AppStorage`](appstorage.md) — A property wrapper type that reflects a value from `UserDefaults` and invalidates a view on a change in value in that user default.
- [`Binding`](binding.md) — A property wrapper type that can read and write a value owned by a source of truth.
- [`Environment`](environment.md) — A property wrapper that reads a value from a view’s environment.
- [`EnvironmentObject`](environmentobject.md) — A property wrapper type for an observable object that a parent or ancestor view supplies.
- [`FetchRequest`](fetchrequest.md) — A property wrapper type that retrieves entities from a Core Data persistent store.
- [`FocusState`](focusstate.md) — A property wrapper type that can read and write a value that SwiftUI updates as the placement of focus within the scene changes.
- [`FocusedBinding`](focusedbinding.md) — A convenience property wrapper for observing and automatically unwrapping state bindings from the focused view or one of its ancestors.
- [`FocusedObject`](focusedobject.md) — A property wrapper type for an observable object supplied by the focused view or one of its ancestors.
- [`FocusedValue`](focusedvalue.md) — A property wrapper for observing values from the focused view or one of its ancestors.
- [`GestureState`](gesturestate.md) — A property wrapper type that updates a property while the user performs a gesture and resets the property back to its initial state when the gesture ends.
- [`NSApplicationDelegateAdaptor`](nsapplicationdelegateadaptor.md) — A property wrapper type that you use to create an AppKit app delegate.
- [`Namespace`](namespace.md) — A dynamic property type that allows access to a namespace defined by the persistent identity of the object containing the property (e.g. a view).
- [`ObservedObject`](observedobject.md) — A property wrapper type that subscribes to an observable object and invalidates a view whenever the observable object changes.
- [`PhysicalMetric`](physicalmetric.md) — Provides access to a value in points that corresponds to the specified physical measurement.
- [`ScaledMetric`](scaledmetric.md) — A dynamic property that scales a numeric value.
- [`SceneStorage`](scenestorage.md) — A property wrapper type that reads and writes to persisted, per-scene storage.
- [`SectionedFetchRequest`](sectionedfetchrequest.md) — A property wrapper type that retrieves entities, grouped into sections, from a Core Data persistent store.
- [`State`](state.md) — A property wrapper type that can read and write a value managed by SwiftUI.
- [`StateObject`](stateobject.md) — A property wrapper type that instantiates an observable object.
- [`UIApplicationDelegateAdaptor`](uiapplicationdelegateadaptor.md) — A property wrapper type that you use to create a UIKit app delegate.
- [`WKApplicationDelegateAdaptor`](wkapplicationdelegateadaptor.md) — A property wrapper that is used in `App` to provide a delegate from WatchKit.
- [`WKExtensionDelegateAdaptor`](wkextensiondelegateadaptor.md) — A property wrapper type that you use to create a WatchKit extension delegate. *(deprecated)*
