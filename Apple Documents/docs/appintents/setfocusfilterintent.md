---
title: "SetFocusFilterIntent"
path: /documentation/appintents/setfocusfilterintent
url: https://developer.apple.com/documentation/appintents/setfocusfilterintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SetFocusFilterIntent

*Protocol*

An interface for providing an app intent that you use to adapt your app’s behavior when Focus changes.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol SetFocusFilterIntent : AppIntent, InstanceDisplayRepresentable
```

## Overview

> **Related sessions from WWDC22**
>
>  Session 10121: [Meet Focus filters](https://developer.apple.com/videos/play/wwdc2022/10121).

## Topics

### Getting the current app configuration

- [`current`](setfocusfilterintent/current.md)
- [`suggestedFocusFilters(for:)`](setfocusfilterintent/suggestedfocusfilters(for_)~eaffc7.md) — You can implement this method to return a list of suggested focus configurations. This is useful when the suggested focus configurations are different from the configuration when the focus is turned off.

### Configuring app context for the Focus

- [`appContext`](setfocusfilterintent/appcontext.md) — An app context that is associated with the focus configuration. The system will retrieve this app context and adapt the system behavior based on the context provided.
- [`invalidateFocusFilterAppContext()`](setfocusfilterintent/invalidatefocusfilterappcontext().md)

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Focus filters

- [Defining your app’s Focus filter](defining-your-app-s-focus-filter.md) — Customize your app’s behavior to reflect the device’s current Focus.
- [`FocusFilterAppContext`](focusfilterappcontext.md) — A type that contains app-specific contextual information for a particular Focus, such as the notification filter criteria to apply.
- [`FocusFilterSuggestionContext`](focusfiltersuggestioncontext.md) — A type you use to suggest app configurations for a given Focus.
