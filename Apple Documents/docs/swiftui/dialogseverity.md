---
title: "DialogSeverity"
path: /documentation/swiftui/dialogseverity
url: https://developer.apple.com/documentation/swiftui/dialogseverity
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# DialogSeverity

*Structure*

The severity of an alert or confirmation dialog.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct DialogSeverity
```

## Overview

You can use dialog severity to indicate that people need to take extra care when interacting with the dialog, like when an action taken from the dialog permanently deletes data.

## Topics

### Getting severities

- [`automatic`](dialogseverity/automatic.md) — The default dialog severity. Alerts that present an error will use `.critical` and all others will use `.standard`.
- [`standard`](dialogseverity/standard.md) — A severity that indicates the dialog is being displayed for the purpose of presenting information to the user.
- [`critical`](dialogseverity/critical.md) — A severity that indicates extra attention should be given to the dialog, for example when unexpected data loss may occur as a result of the action taken.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
