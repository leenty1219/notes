---
title: "EmptySnippetIntent"
path: /documentation/appintents/emptysnippetintent
url: https://developer.apple.com/documentation/appintents/emptysnippetintent
kind: struct
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# EmptySnippetIntent

*Structure*

A snippet intent that renders an empty view.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct EmptySnippetIntent
```

## Overview

You don’t create this type directly. AppIntent uses the default value for functions that expect a `SnippetIntent`.

## Relationships

### Conforms To

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SnippetIntent`](snippetintent.md) — An app intent that presents an interactive snippet onscreen.
