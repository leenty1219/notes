---
title: "state"
path: /documentation/coreml/mltask/state
url: https://developer.apple.com/documentation/coreml/mltask/state
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# state

*Instance Property*

The current state of the machine learning task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var state: MLTaskState { get }
```

## See Also

### Checking the state of a task

- [`MLTaskState`](../mltaskstate.md) — The state of a machine learning task.
- [`error`](error.md) — The underlying error if the task is in a failed state.
