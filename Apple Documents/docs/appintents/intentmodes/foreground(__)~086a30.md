---
title: "foreground(_:)"
path: /documentation/appintents/intentmodes/foreground(_:)
url: https://developer.apple.com/documentation/appintents/intentmodes/foreground(_:)
kind: method
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# foreground(_:)

*Type Method*

Creates and returns a foreground mode with a specified behavior.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func foreground(_ foregroundMode: IntentModes.ForegroundMode) -> IntentModes
```

## Parameters

- `foregroundMode`: The foreground behavior to apply to the app intent. For example, specify [`immediate`](foregroundmode/immediate.md) to bring the app to the foreground before running the app intent.

## Return Value

A set of options that describes the foreground behavior.
