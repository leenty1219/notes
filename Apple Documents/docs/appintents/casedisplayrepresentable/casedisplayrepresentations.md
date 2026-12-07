---
title: "caseDisplayRepresentations"
path: /documentation/appintents/casedisplayrepresentable/casedisplayrepresentations
url: https://developer.apple.com/documentation/appintents/casedisplayrepresentable/casedisplayrepresentations
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# caseDisplayRepresentations

*Type Property*

A dictionary that maps each value to the visual elements that represent it.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static var caseDisplayRepresentations: [Self : DisplayRepresentation] { get }
```

## Default Implementations

### CaseDisplayRepresentable Implementations

- [`caseDisplayRepresentations`](casedisplayrepresentations-7hzcy.md) — Inherits case display representations from the associated union value type.
- [`caseDisplayRepresentations`](casedisplayrepresentations-ael8.md) — A dictionary that maps each value to the visual elements that represent it.
