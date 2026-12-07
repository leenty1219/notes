---
title: "IntentModes.ForegroundMode"
path: /documentation/appintents/intentmodes/foregroundmode
url: https://developer.apple.com/documentation/appintents/intentmodes/foregroundmode
kind: struct
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# IntentModes.ForegroundMode

*Structure*

A type that defines the available foreground behaviors for an app intent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ForegroundMode
```

## Overview

Use this type to specify the foreground behaviors you want to apply to your app intent. Each option specifies when and how the system brings your app to the foreground to perform the app intent’s action.

## Topics

### Type Properties

- [`deferred`](foregroundmode/deferred.md) — An option to bring the app to the foreground while running the intent’s action or shortly before the action completes.
- [`dynamic`](foregroundmode/dynamic.md) — An option to bring the app to the foreground if conditions permit it.
- [`immediate`](foregroundmode/immediate.md) — An option to bring the app to the foreground immediately after the system resolves the intent’s parameters.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
