---
title: "RelevantIntent"
path: /documentation/appintents/relevantintent
url: https://developer.apple.com/documentation/appintents/relevantintent
kind: struct
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# RelevantIntent

*Structure*

A type that stores an app intent and indicates its relevance to someone.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct RelevantIntent
```

## Overview

Use a `RelevantIntent` structure to specify an action someone might want to take and the conditions when the system might want to suggest that action. For example, a sports app might create an action to start playback of a game shortly before that game starts. Specify the action using a [`WidgetConfigurationIntent`](widgetconfigurationintent.md) structure, and register the relevant intent with the system using the [`RelevantIntentManager`](relevantintentmanager.md) type.

## Topics

### Initializers

- [`init(_:widgetKind:relevance:)`](relevantintent/init(__widgetkind_relevance_)~21bc8b.md) — Creates an instance of this type using the specified app intent and relevance information.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.

## See Also

### Intent relevance

- [`RelevantIntentManager`](relevantintentmanager.md) — A type you use to suggest app intents and their current relevance to a person.
- [`RelevantContext`](../relevancekit/relevantcontext.md) — Contextual clues the system uses to show relevant widgets in the Smart Stack on watchOS.
